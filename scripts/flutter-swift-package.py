#!/usr/bin/env python3
"""Build, add and check the Swift package the Flutter package carries for iOS.

Flutter 3.44 and later take the iOS part of a plugin through Swift Package
Manager. They accept a plugin that has `ios/<plugin name>/Package.swift`, and
install CocoaPods for the others. Swift Package Manager cannot run cargokit's
build phase, so this Swift package holds the Rust library already built, as a
dynamic framework inside an XCFramework:

  ios/qr_barcode_scanner/Package.swift
  ios/qr_barcode_scanner/qrcode_ai_scanner.xcframework/

The release builds it from the staged package (scripts/stage-flutter-package.py)
and publishes it inside the pub.dev archive it was built for. An app therefore
downloads nothing else, the version it resolves always holds the library of its
own Rust sources, and pubspec.lock's sha256 covers both. Two digests of those
sources are written in the framework: the crate hash cargokit computes, which
leaves the vendored engine out, and the SHA-256 of every file pub publishes
under rust/. `check` refuses a package whose sources give another one.

The repository holds no Package.swift: a checkout, a git dependency and a
staged package without it build through CocoaPods and cargokit, as before.

  flutter-swift-package.py build --package DIR --toolchain X.Y.Z --archive FILE [--target-dir DIR]
      on macOS with Xcode: three cargo builds, the XCFramework, one .tar.gz
  flutter-swift-package.py add --package DIR --archive FILE [--sha256 HEX]
      check the archive against the staged package, then put it in ios/;
      --sha256 is the digest the job that built it gave
  flutter-swift-package.py check --package DIR
      the same checks on a package that already has it, on any system
  flutter-swift-package.py judge --package DIR --app DIR --log FILE [--simulator]
      an app built with `flutter build ios -v` took the package through Swift
      Package Manager: Flutter's warning, a pod or cargokit in the log is
      refused, and so is an app that does not embed this very library
  flutter-swift-package.py consume --package DIR --app DIR [--simulator] [--test DEVICE]
      what an app developer does: a new Flutter app, the package, a release
      build for a device (a debug one with --simulator), with no Rust tool in
      reach, then `judge`. --test also runs the example's integration tests on
      a booted simulator
  flutter-swift-package.py --self-test

Python >= 3.11, stdlib only. Exit 0 done · 1 refused or failed.
"""

import argparse
import hashlib
import importlib.util
import os
import pathlib
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
PLUGIN = "qr_barcode_scanner"
LIBRARY = "qrcode_ai_scanner"
# The plugin folder Flutter looks for, relative to the package root.
SWIFT_PACKAGE = f"ios/{PLUGIN}"
XCFRAMEWORK = f"{LIBRARY}.xcframework"
FRAMEWORK = f"{LIBRARY}.framework"
INSTALL_NAME = f"@rpath/{FRAMEWORK}/{LIBRARY}"
BUNDLE_IDENTIFIER = "com.qrcode-ai.qr-barcode-scanner"
CRATE_HASH_KEY = "QRCodeAICrateHash"
RUST_DIGEST_KEY = "QRCodeAIRustSHA256"
# XCFramework slice -> its rust targets, their architectures, the bundle's platform name, the
# platform number LC_BUILD_VERSION records (2 iOS, 7 iOS simulator) and the variant.
SLICES = {
    "ios-arm64": (("aarch64-apple-ios",), ("arm64",), "iPhoneOS", 2, None),
    "ios-arm64_x86_64-simulator": (("aarch64-apple-ios-sim", "x86_64-apple-ios"), ("arm64", "x86_64"),
                                   "iPhoneSimulator", 7, "simulator"),
}
DEVICE = "ios-arm64"
DSYM = f"{DEVICE}/dSYMs/{FRAMEWORK}.dSYM/Contents"
CPUS = {0x0100000C: "arm64", 0x01000007: "x86_64"}
# Apple's "required reason" functions a compiled library can import, by category
# (developer.apple.com/documentation/bundleresources/app-privacy-configuration/
# nsprivacyaccessedapitypes/nsprivacyaccessedapitype, read on 25 December 2026).
REQUIRED_REASON = {
    "NSPrivacyAccessedAPICategoryFileTimestamp": {
        "stat", "fstat", "fstatat", "lstat", "getattrlist", "getattrlistbulk", "fgetattrlist", "getattrlistat"},
    "NSPrivacyAccessedAPICategoryDiskSpace": {"statfs", "statvfs", "fstatfs", "fstatvfs"},
    "NSPrivacyAccessedAPICategorySystemBootTime": {"mach_absolute_time"},
}
# What the library uses, and why. Rust's standard library calls fstat on the library file, inside
# the app's own container, to name the functions of a panic (C617.1). It sends nothing anywhere.
DECLARED_REASONS = {"NSPrivacyAccessedAPICategoryFileTimestamp": ["C617.1"]}
PRIVACY = {
    "NSPrivacyTracking": False,
    "NSPrivacyTrackingDomains": [],
    "NSPrivacyCollectedDataTypes": [],
    "NSPrivacyAccessedAPITypes": [
        {"NSPrivacyAccessedAPIType": category, "NSPrivacyAccessedAPITypeReasons": reasons}
        for category, reasons in DECLARED_REASONS.items()],
}
# FlutterFramework is a package only Flutter 3.41 and later generate. The comment names it because
# `flutter build` looks for that word in the plugin of an example app.
PACKAGE_SWIFT = """// swift-tools-version: 5.9
// The iOS library of the Flutter package qr_barcode_scanner, for Swift Package Manager.
//
// The release built it from the Rust sources in ../../rust (crate hash {crate_hash}).
// Dart calls it through dart:ffi, so this package has no Swift code and no dependency on
// FlutterFramework.
import PackageDescription

let package = Package(
  name: "qr_barcode_scanner",
  platforms: [
    .iOS("{ios}")
  ],
  products: [
    .library(name: "qr-barcode-scanner", targets: ["qrcode_ai_scanner"])
  ],
  targets: [
    .binaryTarget(name: "qrcode_ai_scanner", path: "qrcode_ai_scanner.xcframework")
  ]
)
"""


class Refused(Exception):
    pass


def require(condition, message):
    if not condition:
        raise Refused(message)


def script(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), ROOT / "scripts" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# ---------------------------------------------------------------- what the package says


def one(pattern, path, what):
    found = re.findall(pattern, pathlib.Path(path).read_text(), re.MULTILINE)
    require(len(found) == 1, f"{path}: cannot read {what}")
    return found[0]


def rust_digest(package):
    """SHA-256 of rust/ as pub publishes it, the vendored engine included: no build folder, and no hidden
    file but the commit cargo records beside each crate."""
    root, files = package / "rust", {}
    for path in root.rglob("*"):
        parts = path.relative_to(root).parts
        if parts[0] == "target" or any(part.startswith(".") and part != ".cargo_vcs_info.json" for part in parts):
            continue
        require(not path.is_symlink(), f"symlink in {root}: {path}")
        if path.is_file():
            files["/".join(parts)] = path.read_bytes()
    return script("stage-flutter-package").digest(files)


class Identity:
    """What the Swift package must repeat of the staged package it belongs to."""

    def __init__(self, package):
        package = pathlib.Path(package)
        self.crate_hash = script("flutter-precompiled").crate_hash(package / "rust")
        self.rust_digest = rust_digest(package)
        # CFBundleShortVersionString takes three numbers: a pre-release suffix stays out of it.
        self.version = one(r"^version:\s*(\d+\.\d+\.\d+)(?:[-+]\S+)?\s*$", package / "pubspec.yaml", "the version")
        self.ios = one(r"^\s*s\.platform\s*=\s*:ios,\s*'([0-9.]+)'", package / "ios" / f"{PLUGIN}.podspec",
                       "the iOS version")

    def package_swift(self):
        return PACKAGE_SWIFT.replace("{crate_hash}", self.crate_hash).replace("{ios}", self.ios).encode()

    def info_plist(self, platform):
        return {
            "CFBundleDevelopmentRegion": "en",
            "CFBundleExecutable": LIBRARY,
            "CFBundleIdentifier": BUNDLE_IDENTIFIER,
            "CFBundleInfoDictionaryVersion": "6.0",
            "CFBundleName": LIBRARY,
            "CFBundlePackageType": "FMWK",
            "CFBundleShortVersionString": self.version,
            "CFBundleSupportedPlatforms": [platform],
            "CFBundleVersion": self.version,
            "MinimumOSVersion": self.ios,
            CRATE_HASH_KEY: self.crate_hash,
            RUST_DIGEST_KEY: self.rust_digest,
        }


# ---------------------------------------------------------------- Mach-O


def text(data, offset):
    return data[offset:data.index(b"\0", offset)].decode()


def slices(data):
    """architecture -> bytes of each Mach-O image of a thin or universal file."""
    require(len(data) >= 32, "not a Mach-O file")
    if data[:4] == b"\xca\xfe\xba\xbe":
        count = struct.unpack_from(">I", data, 4)[0]
        require(0 < count < 8, "invalid universal header")
        parts = [struct.unpack_from(">5I", data, 8 + 20 * index) for index in range(count)]
        images = [data[offset:offset + size] for _, _, offset, size, _ in parts]
    else:
        images = [data]
    result = {}
    for image in images:
        require(image[:4] == b"\xcf\xfa\xed\xfe", "not a 64-bit Mach-O file")
        cpu = CPUS.get(struct.unpack_from("<I", image, 4)[0])
        require(cpu and cpu not in result, "unknown or repeated architecture")
        result[cpu] = image
    return result


def image_facts(image):
    """What the load commands and the symbol table of one image say."""
    _, _, _, filetype, count, _, _, _ = struct.unpack_from("<8I", image)
    facts = {"filetype": filetype, "libraries": [], "rpaths": [], "id": None, "platform": None, "minimum": None,
             "uuid": None, "imports": set(), "exports": set()}
    offset = 32
    for _ in range(count):
        command, size = struct.unpack_from("<2I", image, offset)
        require(size >= 8 and offset + size <= len(image), "invalid load command")
        if command in (0xC, 0xD, 0x80000018, 0x8000001F, 0x20):
            name = text(image, offset + struct.unpack_from("<I", image, offset + 8)[0])
            if command == 0xD:
                facts["id"] = name
            else:
                facts["libraries"].append(name)
        elif command == 0x8000001C:
            facts["rpaths"].append(text(image, offset + struct.unpack_from("<I", image, offset + 8)[0]))
        elif command == 0x32:
            platform, minimum = struct.unpack_from("<2I", image, offset + 8)
            facts["platform"], facts["minimum"] = platform, (minimum >> 16, minimum >> 8 & 0xFF)
        elif command == 0x1B:
            facts["uuid"] = image[offset + 8:offset + 24].hex()
        elif command == 0x2:
            symbols, number, strings, _ = struct.unpack_from("<4I", image, offset + 8)
            for index in range(number):
                name, kind, section, _, _ = struct.unpack_from("<IBBHQ", image, symbols + 16 * index)
                # N_EXT without N_STAB: section 0 is an import, any other one an export.
                if kind & 0x01 and not kind & 0xE0:
                    symbol = text(image, strings + name).removeprefix("_").split("$")[0]
                    facts["exports" if section else "imports"].add(symbol)
        offset += size
    return facts


def library_facts(files, name):
    """architecture -> image_facts of the Mach-O file NAME; a file cut short is refused, not a crash."""
    try:
        return {architecture: image_facts(image) for architecture, image in slices(files[name]).items()}
    except (struct.error, IndexError, ValueError) as error:
        raise Refused(f"{name}: unreadable Mach-O file ({error})") from None
    except Refused as error:
        raise Refused(f"{name}: {error}") from None


# ---------------------------------------------------------------- the check


def expected_files():
    names = {"Package.swift", f"{XCFRAMEWORK}/Info.plist", f"{XCFRAMEWORK}/{DSYM}/Info.plist",
             f"{XCFRAMEWORK}/{DSYM}/Resources/DWARF/{LIBRARY}"}
    for name in SLICES:
        names |= {f"{XCFRAMEWORK}/{name}/{FRAMEWORK}/{file}" for file in (LIBRARY, "Info.plist", "PrivacyInfo.xcprivacy")}
    return names


def plist(files, name):
    try:
        return plistlib.loads(files[name])
    except (plistlib.InvalidFileException, ValueError) as error:
        raise Refused(f"{name}: {error}") from None


def check_library(files, name, identity):
    """The library of one slice: what it is, what it needs and what it exports."""
    _, architectures, _, platform, _ = SLICES[name]
    where = f"{XCFRAMEWORK}/{name}/{FRAMEWORK}/{LIBRARY}"
    images = library_facts(files, where)
    require(set(images) == set(architectures), f"{where}: architectures {sorted(images)}, not {sorted(architectures)}")
    uuids = {}
    for architecture, facts in images.items():
        label = f"{where} ({architecture})"
        require(facts["filetype"] == 6, f"{label}: not a dynamic library")
        require(facts["id"] == INSTALL_NAME, f"{label}: install name {facts['id']}, not {INSTALL_NAME}")
        require(facts["platform"] == platform, f"{label}: platform {facts['platform']}, not {platform}")
        # Apple silicon simulators start at iOS 14: the linker raises the minimum of that slice alone.
        minimum = tuple(int(part) for part in f"{identity.ios}.0".split(".")[:2])
        allowed = {minimum, max(minimum, (14, 0))} if platform == 7 and architecture == "arm64" else {minimum}
        require(facts["minimum"] in allowed, f"{label}: built for iOS {facts['minimum']}, not {identity.ios}")
        outside = [library for library in facts["libraries"]
                   if not library.startswith(("/usr/lib/", "/System/Library/Frameworks/"))]
        require(not outside and not facts["rpaths"], f"{label}: needs {outside or facts['rpaths']}")
        require("frb_get_rust_content_hash" in facts["exports"],
                f"{label}: does not export the functions flutter_rust_bridge calls")
        used = {category for category, names in REQUIRED_REASON.items() if names & facts["imports"]}
        require(used <= set(DECLARED_REASONS),
                f"{label}: uses {sorted(used - set(DECLARED_REASONS))}, which PrivacyInfo.xcprivacy does not declare")
        uuids[architecture] = facts["uuid"]
    return uuids


def check_files(files, identity):
    """FILES (path relative to ios/qr_barcode_scanner -> bytes) are the Swift package of IDENTITY."""
    names, expected = set(files), expected_files()
    require(names == expected, f"files missing {sorted(expected - names)}, unexpected {sorted(names - expected)}")
    require(files["Package.swift"] == identity.package_swift(), "Package.swift is not the one this package gives")
    index = plist(files, f"{XCFRAMEWORK}/Info.plist")
    require(index.get("CFBundlePackageType") == "XFWK", f"{XCFRAMEWORK}/Info.plist is not an XCFramework's")
    listed = {library.get("LibraryIdentifier"): library for library in index.get("AvailableLibraries", [])}
    require(set(listed) == set(SLICES), f"XCFramework slices {sorted(map(str, listed))}, not {sorted(SLICES)}")
    uuids = {}
    for name, (_, architectures, platform, _, variant) in SLICES.items():
        library = listed[name]
        require(library.get("LibraryPath") == FRAMEWORK and library.get("SupportedPlatform") == "ios"
                and sorted(library.get("SupportedArchitectures", [])) == sorted(architectures)
                and library.get("SupportedPlatformVariant") == variant
                and library.get("DebugSymbolsPath") == ("dSYMs" if name == DEVICE else None),
                f"the XCFramework describes {name} as {library}")
        info = plist(files, f"{XCFRAMEWORK}/{name}/{FRAMEWORK}/Info.plist")
        require(info.get(CRATE_HASH_KEY) == identity.crate_hash,
                f"{name} was built from crate {info.get(CRATE_HASH_KEY)}, this package's is {identity.crate_hash}")
        require(info.get(RUST_DIGEST_KEY) == identity.rust_digest, f"{name} was built from other files of rust/: "
                f"sha256 {info.get(RUST_DIGEST_KEY)}, this package's is {identity.rust_digest}")
        require(info == identity.info_plist(platform), f"{name}: Info.plist is not the one this package gives")
        require(plist(files, f"{XCFRAMEWORK}/{name}/{FRAMEWORK}/PrivacyInfo.xcprivacy") == PRIVACY,
                f"{name}: PrivacyInfo.xcprivacy is not the declared one")
        uuids[name] = check_library(files, name, identity)
    symbols = library_facts(files, f"{XCFRAMEWORK}/{DSYM}/Resources/DWARF/{LIBRARY}")
    require({name: facts["uuid"] for name, facts in symbols.items()} == uuids[DEVICE],
            "the dSYM does not belong to the device library")


def read_package(package):
    """The Swift package's files inside PACKAGE, or None when it carries none."""
    root = pathlib.Path(package) / SWIFT_PACKAGE
    if not root.exists() and not root.is_symlink():
        return None
    require(root.is_dir() and not root.is_symlink(), f"{SWIFT_PACKAGE} is not a directory")
    return script("stage-flutter-package").read_tree(root)


def check(package):
    files = read_package(package)
    require(files is not None, f"{package} has no {SWIFT_PACKAGE}")
    identity = Identity(package)
    check_files(files, identity)
    return files, identity


# ---------------------------------------------------------------- the build


def run(*arguments, **options):
    proc = subprocess.run([str(argument) for argument in arguments], check=False, **options)
    require(proc.returncode == 0, f"{pathlib.Path(str(arguments[0])).name} {arguments[1]} exited {proc.returncode}")
    return proc


def framework(out, name, libraries, identity):
    """One slice's framework from the cargo-built LIBRARIES, and the device's dSYM."""
    work = out / f"work-{name}"
    work.mkdir()
    library = work / LIBRARY
    run("xcrun", "lipo", "-create", *libraries, "-output", library)
    run("xcrun", "install_name_tool", "-id", INSTALL_NAME, library, stderr=subprocess.DEVNULL)
    symbols = None
    if name == DEVICE:
        symbols = out / f"{FRAMEWORK}.dSYM"
        run("xcrun", "dsymutil", library, "-o", symbols, stderr=subprocess.DEVNULL)
        # dsymutil's relocation map only serves to relink and names a folder of this machine.
        shutil.rmtree(symbols / "Contents" / "Resources" / "Relocations", ignore_errors=True)
    run("xcrun", "strip", "-x", library, stderr=subprocess.DEVNULL)
    # An ad hoc signature: Xcode replaces it with the app's when it embeds the framework.
    run("xcrun", "codesign", "--force", "--sign", "-", library, stderr=subprocess.DEVNULL)
    bundle = out / name / FRAMEWORK
    bundle.mkdir(parents=True)
    shutil.copyfile(library, bundle / LIBRARY)
    (bundle / "Info.plist").write_bytes(plistlib.dumps(identity.info_plist(SLICES[name][2])))
    (bundle / "PrivacyInfo.xcprivacy").write_bytes(plistlib.dumps(PRIVACY))
    return bundle, symbols


def build(package, toolchain, archive, target_dir=None):
    package, archive = pathlib.Path(package).resolve(), pathlib.Path(archive)
    require(re.fullmatch(r"\d+\.\d+\.\d+", toolchain), f"toolchain {toolchain} is not an exact version")
    require(not archive.exists(), f"{archive} exists")
    require(read_package(package) is None, f"{package} already has {SWIFT_PACKAGE}")
    identity = Identity(package)
    stage = script("stage-flutter-package")
    # `strip = true` in the crate's release profile would leave nothing to name the functions of a
    # crash with: the build keeps the symbols, the dSYM takes them and the library loses them here.
    environment = dict(os.environ, IPHONEOS_DEPLOYMENT_TARGET=identity.ios, CARGO_PROFILE_RELEASE_STRIP="none")
    with tempfile.TemporaryDirectory() as temp:
        temp = pathlib.Path(temp).resolve()
        targets = pathlib.Path(target_dir).resolve() if target_dir else temp / "target"
        arguments = ["-create-xcframework"]
        for name, (triples, *_) in SLICES.items():
            for triple in triples:
                run("rustup", "run", toolchain, "cargo", "build", "--locked", "--release", "--lib",
                    "--manifest-path", package / "rust" / "Cargo.toml", "--target", triple,
                    "--target-dir", targets, env=environment)
            bundle, symbols = framework(temp, name, [targets / triple / "release" / f"lib{LIBRARY}.dylib"
                                                     for triple in triples], identity)
            arguments += ["-framework", bundle] + (["-debug-symbols", symbols] if symbols else [])
        root = temp / "swift-package"
        root.mkdir()
        run("xcodebuild", *arguments, "-output", root / XCFRAMEWORK, stdout=subprocess.DEVNULL)
        (root / "Package.swift").write_bytes(identity.package_swift())
        files = stage.read_tree(root)
        check_files(files, identity)
    archive.write_bytes(stage.archive_bytes(files))
    return files, identity


def add(package, archive, sha256=None):
    package = pathlib.Path(package)
    require(read_package(package) is None, f"{package} already has {SWIFT_PACKAGE}")
    data = pathlib.Path(archive).read_bytes()
    if sha256 is not None:
        require(re.fullmatch(r"[0-9a-f]{64}", sha256), f"--sha256 is not 64 hexadecimal characters: {sha256!r}")
        found = hashlib.sha256(data).hexdigest()
        require(found == sha256, f"{archive} is not the archive the build job made: sha256 {found}, not {sha256}")
    stage = script("stage-flutter-package")
    files = stage.read_archive(data)
    identity = Identity(package)
    check_files(files, identity)
    root = package / SWIFT_PACKAGE
    stage.write_tree(root, files)
    # As Xcode builds it; pub keeps that bit in the published archive.
    for name in SLICES:
        (root / XCFRAMEWORK / name / FRAMEWORK / LIBRARY).chmod(0o755)
    return files, identity


# ---------------------------------------------------------------- a new app


MAIN_DART = """import 'package:flutter/widgets.dart';
import 'package:qr_barcode_scanner/qr_barcode_scanner.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await QrcodeAiScanner.init();
  runApp(const SizedBox.shrink());
}
"""
# What `flutter build -v` prints when a plugin has no Swift package, when it installs pods and when
# cargokit builds or downloads a library.
UNWANTED = ("do not support Swift Package Manager", "Running pod install", "CocoaPods not installed", "build_pod.sh")


def judge_app(app, simulator, log, files):
    """The built APP took FILES, the Swift package, through Swift Package Manager alone."""
    lines = [line.strip() for line in log.splitlines()]
    hits = [line for line in lines if any(text in line for text in UNWANTED)]
    require(not hits, f"the build log says: {hits[0] if hits else ''}")
    require(not (app / "ios" / "Podfile").exists() and not (app / "ios" / "Pods").exists(), "the app has a Podfile")
    slice_name = "ios-arm64_x86_64-simulator" if simulator else DEVICE
    bundle = app / "build" / "ios" / ("iphonesimulator" if simulator else "iphoneos") / "Runner.app"
    embedded = bundle / "Frameworks" / FRAMEWORK
    require((embedded / LIBRARY).is_file(), f"{bundle} embeds no {FRAMEWORK}")
    source = f"{XCFRAMEWORK}/{slice_name}/{FRAMEWORK}"
    built = {name: (embedded / name).read_bytes() for name in (LIBRARY, "Info.plist", "PrivacyInfo.xcprivacy")}
    require(plistlib.loads(built["PrivacyInfo.xcprivacy"]) == PRIVACY, "the embedded privacy manifest differs")
    embedded_info, info = plistlib.loads(built["Info.plist"]), plistlib.loads(files[f"{source}/Info.plist"])
    for key in (CRATE_HASH_KEY, RUST_DIGEST_KEY):
        require(embedded_info.get(key) == info[key], f"the app embeds a library whose {key} is {embedded_info.get(key)}")
    # Xcode signs the library again and can drop an architecture: the UUID of each one stays.
    held, taken = library_facts(files, f"{source}/{LIBRARY}"), library_facts(built, LIBRARY)
    given = {name: facts["uuid"] for name, facts in held.items()}
    found = {name: facts["uuid"] for name, facts in taken.items()}
    require(found and found.items() <= given.items(), f"the app embeds library {found}, the package holds {given}")
    # Dart looks these functions up by name: an app without them builds, and fails when it runs.
    for name, facts in taken.items():
        lost = {symbol for symbol in held[name]["exports"] if symbol.startswith("frb")} - facts["exports"]
        require(not lost, f"the embedded library ({name}) lost the functions Dart calls: {sorted(lost)[:3]}")
    return found, len(built[LIBRARY])


def judge(package, app, log, simulator):
    package, app = pathlib.Path(package).resolve(), pathlib.Path(app).resolve()
    files, identity = check(package)
    found, size = judge_app(app, simulator, pathlib.Path(log).read_text(encoding="utf-8", errors="replace"), files)
    print(f"{PLUGIN} {identity.version} in {app.name} through Swift Package Manager: {FRAMEWORK} embedded, "
          f"{size} bytes, crate hash {identity.crate_hash}, {', '.join(f'{name} {uuid}' for name, uuid in found.items())}")


def consume(package, app, simulator, device):
    package, app = pathlib.Path(package).resolve(), pathlib.Path(app).resolve()
    require(not app.exists(), f"{app} exists")
    with tempfile.TemporaryDirectory() as temp:
        path = script("flutter-precompiled").path_without_rust(os.environ["PATH"], pathlib.Path(temp) / "path")
        environment = dict(os.environ, PATH=path)

        def flutter(*arguments, cwd=app, **options):
            executable = shutil.which("flutter", path=path)
            require(executable, "no flutter on PATH")
            return run(executable, *arguments, cwd=cwd, env=environment, **options)

        flutter("create", "--platforms=ios", "--org", "com.example", "--project-name", "swift_consumer", app,
                cwd=app.parent, stdout=subprocess.DEVNULL)
        flutter("pub", "add", f'{PLUGIN}:{{"path":"{package}"}}')
        shutil.rmtree(app / "test")
        (app / "lib" / "main.dart").write_text(MAIN_DART)
        log = app / "swift-package-build.log"
        with log.open("w") as output:
            arguments = ("--debug", "--simulator") if simulator else ("--release", "--no-codesign")
            try:
                flutter("build", "ios", *arguments, "-v", stdout=output, stderr=subprocess.STDOUT)
            except Refused:
                print("\n".join(log.read_text().splitlines()[-80:]))
                raise
        judge(package, app, log, simulator)
        if device:
            for folder in ("assets", "integration_test"):
                shutil.copytree(package / "example" / folder, app / folder)
            pubspec = (app / "pubspec.yaml").read_text()
            require(pubspec.count("\nflutter:\n") == 1, "the new app's pubspec has no flutter: block")
            assets = "".join(f"    - assets/{file.name}\n" for file in sorted((app / "assets").iterdir()))
            (app / "pubspec.yaml").write_text(pubspec.replace("\nflutter:\n", f"\nflutter:\n  assets:\n{assets}"))
            flutter("pub", "add", 'dev:integration_test:{"sdk":"flutter"}')
            flutter("test", "integration_test", "-d", device, "--reporter", "expanded")


def report(files, identity, verb):
    size = sum(map(len, files.values()))
    print(f"{verb}: {PLUGIN} {identity.version}, crate hash {identity.crate_hash}, rust/ sha256 {identity.rust_digest}, "
          f"{len(files)} files, {size} bytes")
    for name in SLICES:
        path = f"{XCFRAMEWORK}/{name}/{FRAMEWORK}/{LIBRARY}"
        print(f"  {path} {len(files[path])} bytes sha256 {hashlib.sha256(files[path]).hexdigest()}")


# ---------------------------------------------------------------- self-test


def fake_image(cpu, platform, minimum, identifier=INSTALL_NAME, libraries=("/usr/lib/libSystem.B.dylib",),
               imports=("_fstat",), exports=("_frb_get_rust_content_hash",), uuid=b"\1" * 16, filetype=6):
    """The smallest 64-bit Mach-O image with the commands image_facts reads."""
    def named(command, name, extra):
        body = name.encode() + b"\0"
        body += b"\0" * (-(12 + len(extra) + len(body)) % 8)
        return struct.pack("<3I", command, 12 + len(extra) + len(body), 12 + len(extra)) + extra + body

    commands = [named(0xD, identifier, b"\0" * 12)] + [named(0xC, name, b"\0" * 12) for name in libraries]
    commands.append(struct.pack("<6I", 0x32, 24, platform, minimum[0] << 16 | minimum[1] << 8, 27 << 16, 0))
    commands.append(struct.pack("<2I", 0x1B, 24) + uuid)
    strings, table = b"\0", b""
    for names, section in ((imports, 0), (exports, 1)):
        for name in names:
            table += struct.pack("<IBBHQ", len(strings), 0x01 | (0x0E if section else 0), section, 0, 0)
            strings += name.encode() + b"\0"
    size = sum(map(len, commands)) + 24
    commands.append(struct.pack("<6I", 0x2, 24, 32 + size, len(table) // 16, 32 + size + len(table), len(strings)))
    header = struct.pack("<8I", 0xFEEDFACF, {name: number for number, name in CPUS.items()}[cpu], 0, filetype,
                         len(commands), size, 0, 0)
    return header + b"".join(commands) + table + strings


def fake_universal(*images):
    offset, entries, body = 8 + 20 * len(images), b"", b""
    for image in images:
        entries += struct.pack(">5I", struct.unpack_from("<I", image, 4)[0], 0, offset + len(body), len(image), 0)
        body += image
    return struct.pack(">2I", 0xCAFEBABE, len(images)) + entries + body


def fixture(identity):
    """A complete Swift package of IDENTITY around fake libraries, for the self-tests."""
    libraries, files = [], {"Package.swift": identity.package_swift()}
    images = {DEVICE: fake_image("arm64", 2, (13, 0)), "ios-arm64_x86_64-simulator": fake_universal(
        fake_image("arm64", 7, (14, 0)), fake_image("x86_64", 7, (13, 0)))}
    for name, (_, architectures, platform, _, variant) in SLICES.items():
        bundle = f"{XCFRAMEWORK}/{name}/{FRAMEWORK}"
        files |= {f"{bundle}/{LIBRARY}": images[name], f"{bundle}/PrivacyInfo.xcprivacy": plistlib.dumps(PRIVACY),
                  f"{bundle}/Info.plist": plistlib.dumps(identity.info_plist(platform))}
        library = {"LibraryIdentifier": name, "LibraryPath": FRAMEWORK, "BinaryPath": f"{FRAMEWORK}/{LIBRARY}",
                   "SupportedArchitectures": list(architectures), "SupportedPlatform": "ios"}
        library |= {"SupportedPlatformVariant": variant} if variant else {"DebugSymbolsPath": "dSYMs"}
        libraries.append(library)
    files[f"{XCFRAMEWORK}/Info.plist"] = plistlib.dumps(
        {"AvailableLibraries": libraries, "CFBundlePackageType": "XFWK", "XCFrameworkFormatVersion": "1.0"})
    files[f"{XCFRAMEWORK}/{DSYM}/Info.plist"] = plistlib.dumps({"CFBundlePackageType": "dSYM"})
    files[f"{XCFRAMEWORK}/{DSYM}/Resources/DWARF/{LIBRARY}"] = fake_image("arm64", 2, (13, 0), filetype=10)
    return files


def self_test():
    class Tests(unittest.TestCase):
        def setUp(self):
            self.temp = pathlib.Path(tempfile.mkdtemp())
            self.package = self.temp / "package"
            for name, data in {
                "pubspec.yaml": "name: qr_barcode_scanner\nversion: 1.2.3\n",
                "ios/qr_barcode_scanner.podspec": "Pod::Spec.new do |s|\n  s.platform = :ios, '13.0'\nend\n",
                "rust/Cargo.toml": '[package]\nname = "qrcode_ai_scanner"\n',
                "rust/src/lib.rs": "pub fn scan() {}\n",
                "rust/vendor/qrcode-barcode-scanner/src/lib.rs": "pub fn decode() {}\n",
            }.items():
                (self.package / name).parent.mkdir(parents=True, exist_ok=True)
                (self.package / name).write_text(data)
            self.identity = Identity(self.package)

        def tearDown(self):
            shutil.rmtree(self.temp)

        def files(self):
            return fixture(self.identity)

        def refused(self, message, **changes):
            """The complete package with CHANGES (path or slice -> new bytes) is refused with MESSAGE."""
            files = self.files() | {
                f"{XCFRAMEWORK}/{DEVICE}/{FRAMEWORK}/{LIBRARY}" if name == "device" else name: data
                for name, data in changes.items()}
            with self.assertRaisesRegex(Refused, message):
                check_files({name: data for name, data in files.items() if data is not None}, self.identity)

        def test_complete_package_passes(self):
            check_files(self.files(), self.identity)

        def test_manifest(self):
            manifest = self.identity.package_swift().decode()
            # Flutter requires these exact names: the plugin's for the package, dashes in the product.
            self.assertTrue(manifest.startswith("// swift-tools-version: 5.9\n"))
            self.assertIn('  name: "qr_barcode_scanner",\n', manifest)
            self.assertIn('.library(name: "qr-barcode-scanner", targets: ["qrcode_ai_scanner"])', manifest)
            self.assertIn('.iOS("13.0")', manifest)
            self.assertIn(self.identity.crate_hash, manifest)
            self.assertIn("FlutterFramework", manifest)
            self.assertNotIn("{", manifest)
            self.refused("Package.swift", **{"Package.swift": manifest.replace("13.0", "15.0").encode()})

        def test_binary_of_other_sources_is_refused(self):
            files = self.files()
            (self.package / "rust" / "src" / "lib.rs").write_text("pub fn scan() { /* changed */ }\n")
            changed = Identity(self.package)
            self.assertNotEqual(changed.crate_hash, self.identity.crate_hash)
            with self.assertRaisesRegex(Refused, "Package.swift is not the one"):
                check_files(files, changed)
            with self.assertRaisesRegex(Refused, f"built from crate {self.identity.crate_hash}"):
                check_files(files | {"Package.swift": changed.package_swift()}, changed)

        def test_binary_of_another_engine_is_refused(self):
            # cargokit's crate hash reads src and the root files of rust/, never the vendored crates.
            files, engine = self.files(), self.package / "rust" / "vendor" / "qrcode-barcode-scanner"
            for path in (engine / "src" / "lib.rs", engine / "src" / "new.rs", engine / ".cargo_vcs_info.json"):
                before = path.read_bytes() if path.exists() else None
                path.write_text("changed\n")
                changed = Identity(self.package)
                self.assertEqual(changed.crate_hash, self.identity.crate_hash)
                with self.subTest(path=path.name), self.assertRaisesRegex(Refused, "built from other files of rust/"):
                    check_files(files, changed)
                path.write_bytes(before) if before is not None else path.unlink()
            check_files(files, Identity(self.package))

        def test_rust_digest_reads_what_pub_publishes(self):
            # pub leaves out rust/target and hidden files, but for the commit cargo records beside each crate.
            for name in (".gitignore", "target/release/libqrcode_ai_scanner.dylib"):
                (self.package / "rust" / name).parent.mkdir(parents=True, exist_ok=True)
                (self.package / "rust" / name).write_text("local\n")
            check_files(self.files(), Identity(self.package))
            (self.package / "rust" / "src" / "link.rs").symlink_to("lib.rs")
            with self.assertRaisesRegex(Refused, "symlink"):
                Identity(self.package)

        def test_exact_file_list(self):
            self.refused("unexpected .*Sources/plugin.swift", **{"Sources/plugin.swift": b""})
            self.refused("missing .*xcframework/Info.plist", **{f"{XCFRAMEWORK}/Info.plist": None})
            self.refused("missing .*PrivacyInfo", **{f"{XCFRAMEWORK}/{DEVICE}/{FRAMEWORK}/PrivacyInfo.xcprivacy": None})

        def test_library_rules(self):
            self.refused("architectures", device=fake_image("x86_64", 2, (13, 0)))
            self.refused("not a dynamic library", device=fake_image("arm64", 2, (13, 0), filetype=1))
            self.refused("platform 7, not 2", device=fake_image("arm64", 7, (13, 0)))
            self.refused("built for iOS", device=fake_image("arm64", 2, (14, 0)))
            self.refused("install name", device=fake_image("arm64", 2, (13, 0), identifier="/tmp/target/lib.dylib"))
            self.refused("needs .*homebrew", device=fake_image("arm64", 2, (13, 0), libraries=("/opt/homebrew/lib/z",)))
            self.refused("flutter_rust_bridge", device=fake_image("arm64", 2, (13, 0), exports=("_other",)))
            self.refused("not a 64-bit Mach-O", device=b"!<arch>\n" + b"\0" * 64)
            self.refused("invalid load command", device=fake_image("arm64", 2, (13, 0))[:200])
            self.refused("unreadable Mach-O file", device=fake_image("arm64", 2, (13, 0))[:-30])
            self.refused("dSYM does not belong", device=fake_image("arm64", 2, (13, 0), uuid=b"\2" * 16))

        def test_undeclared_required_reason_is_refused(self):
            for symbol, category in (("_mach_absolute_time", "SystemBootTime"), ("_statfs$INODE64", "DiskSpace")):
                self.refused(f"{category}.*does not declare",
                             device=fake_image("arm64", 2, (13, 0), imports=("_fstat", symbol)))

        def test_add_takes_the_archive_its_builder_hashed(self):
            archive = self.temp / "swift.tar.gz"
            archive.write_bytes(script("stage-flutter-package").archive_bytes(self.files()))
            built = hashlib.sha256(archive.read_bytes()).hexdigest()
            for digest in ("", "0" * 63, built.upper(), f"{built}  swift.tar.gz", "0" * 64):
                with self.assertRaisesRegex(Refused, "64 hexadecimal|is not the archive the build job made"):
                    add(self.package, archive, digest)
                self.assertFalse((self.package / SWIFT_PACKAGE).exists())
            add(self.package, archive, built)
            library = self.package / SWIFT_PACKAGE / XCFRAMEWORK / DEVICE / FRAMEWORK / LIBRARY
            self.assertTrue(os.access(library, os.X_OK))
            self.assertFalse(os.access(self.package / SWIFT_PACKAGE / "Package.swift", os.X_OK))

        def test_add_once_and_check(self):
            stage = script("stage-flutter-package")
            archive = self.temp / "swift.tar.gz"
            archive.write_bytes(stage.archive_bytes(self.files()))
            with self.assertRaisesRegex(Refused, "has no ios/qr_barcode_scanner"):
                check(self.package)
            add(self.package, archive)
            files, _ = check(self.package)
            self.assertEqual(files, self.files())
            with self.assertRaisesRegex(Refused, "already has"):
                add(self.package, archive)

        def app(self, files, simulator=False):
            """What `flutter build ios` leaves of an app that took FILES through Swift Package Manager."""
            app = self.temp / "app"
            shutil.rmtree(app, ignore_errors=True)
            name = "ios-arm64_x86_64-simulator" if simulator else DEVICE
            bundle = app / "build" / "ios" / ("iphonesimulator" if simulator else "iphoneos") / "Runner.app"
            (bundle / "Frameworks" / FRAMEWORK).mkdir(parents=True)
            (app / "ios").mkdir()
            for file in (LIBRARY, "Info.plist", "PrivacyInfo.xcprivacy"):
                (bundle / "Frameworks" / FRAMEWORK / file).write_bytes(files[f"{XCFRAMEWORK}/{name}/{FRAMEWORK}/{file}"])
            return app

        def test_a_new_app_takes_this_very_library(self):
            files, log = self.files(), "Running Xcode build...\nXcode build done.\n"
            self.assertEqual(judge_app(self.app(files), False, log, files)[0], {"arm64": "01" * 16})
            found, _ = judge_app(self.app(files, simulator=True), True, log, files)
            self.assertEqual(set(found), {"arm64", "x86_64"})
            warning = ("The following plugins do not support Swift Package Manager for ios:\n  - qr_barcode_scanner\n"
                       "This will become an error in a future version of Flutter.")
            for line in (warning, "[  +12 ms] Running pod install...", "Warning: CocoaPods not installed. Skipping",
                         "+ sh ../cargokit/build_pod.sh ../rust qrcode_ai_scanner"):
                with self.assertRaisesRegex(Refused, "the build log says"):
                    judge_app(self.app(files), False, log + line, files)
            app = self.app(files)
            (app / "ios" / "Podfile").write_text("")
            with self.assertRaisesRegex(Refused, "has a Podfile"):
                judge_app(app, False, log, files)
            library = "build/ios/iphoneos/Runner.app/Frameworks/qrcode_ai_scanner.framework/qrcode_ai_scanner"
            app = self.app(files)
            (app / library).write_bytes(fake_image("arm64", 2, (13, 0), uuid=b"\3" * 16))
            with self.assertRaisesRegex(Refused, "the app embeds library"):
                judge_app(app, False, log, files)
            (app / library).write_bytes(fake_image("arm64", 2, (13, 0), uuid=b"\1" * 16, exports=["other"]))
            with self.assertRaisesRegex(Refused, "lost the functions Dart calls"):
                judge_app(app, False, log, files)
            (app / library).unlink()
            with self.assertRaisesRegex(Refused, "embeds no qrcode_ai_scanner.framework"):
                judge_app(app, False, log, files)

        def test_the_repository_holds_no_swift_package(self):
            self.assertIsNone(read_package(ROOT / "bindings" / "flutter"),
                              "a checkout has no built library: Flutter must take its CocoaPods path")

    suite = unittest.defaultTestLoader.loadTestsFromTestCase(Tests)
    return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="command")
    command = commands.add_parser("build")
    command.add_argument("--package", type=pathlib.Path, required=True)
    command.add_argument("--toolchain", required=True)
    command.add_argument("--archive", type=pathlib.Path, required=True)
    command.add_argument("--target-dir", type=pathlib.Path)
    command = commands.add_parser("add")
    command.add_argument("--package", type=pathlib.Path, required=True)
    command.add_argument("--archive", type=pathlib.Path, required=True)
    command.add_argument("--sha256", metavar="HEX")
    command = commands.add_parser("check")
    command.add_argument("--package", type=pathlib.Path, required=True)
    command = commands.add_parser("judge")
    command.add_argument("--package", type=pathlib.Path, required=True)
    command.add_argument("--app", type=pathlib.Path, required=True)
    command.add_argument("--log", type=pathlib.Path, required=True)
    command.add_argument("--simulator", action="store_true")
    command = commands.add_parser("consume")
    command.add_argument("--package", type=pathlib.Path, required=True)
    command.add_argument("--app", type=pathlib.Path, required=True)
    command.add_argument("--simulator", action="store_true")
    command.add_argument("--test", metavar="DEVICE")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.command == "build":
        report(*build(args.package, args.toolchain, args.archive, args.target_dir), "built")
    elif args.command == "add":
        report(*add(args.package, args.archive, args.sha256), "added")
    elif args.command == "check":
        report(*check(args.package), "checked")
    elif args.command == "judge":
        judge(args.package, args.app, args.log, args.simulator)
    elif args.command == "consume":
        consume(args.package, args.app, args.simulator, args.test)
    else:
        parser.error("give a command or --self-test")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (Refused, OSError, ValueError) as error:
        sys.exit(f"flutter-swift-package: {error}")
