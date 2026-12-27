#!/usr/bin/env python3
"""Negative release witnesses for the Pi package; no network, npm credentials or publication.

The environment, registry and readback checks it shares with the MCP server are tested in
test-mcp-release.py.
"""

import importlib.util
import io
import json
import os
import shutil
import tarfile
import tempfile
import unittest
import urllib.error
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("pi_release", Path(__file__).with_name("pi-release.py"))
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)


class ReleaseBoundaries(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="qrscan-pi-release-tests-")
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name).resolve()
        self.version = release.metadata()["version"]
        self.name = f"qrcode-ai-com-pi-qrcode-barcode-scanner-{self.version}.tgz"
        self.archive = self.make_archive()

    def make_archive(self, change=None, extra=(), without=()):
        """The archive npm packs from the reviewed files, with one CHANGE."""
        contents = {name: (release.ROOT / path).read_bytes() for name, path in release.sources().items() if name not in without}
        archive = self.directory / self.name
        with tarfile.open(archive, "w:gz") as tar:
            for name, data in [*contents.items(), *extra]:
                member = tarfile.TarInfo("package/" + name)
                member.mode = 0o644
                if change:
                    data = change(name, member, data)
                member.size = len(data)
                tar.addfile(member, io.BytesIO(data) if member.isfile() else None)
        return archive

    def source_copy(self):
        root = self.directory / "source"
        for folder in (release.FOLDER, release.SKILL):
            shutil.copytree(release.ROOT / folder, root / folder)
        shutil.copyfile(release.ROOT / "LICENSE", root / "LICENSE")
        return root

    def receipt(self):
        path = self.directory / "receipt.json"
        release.npm.write_json(path, release.archive_info(self.archive))
        return path, release.npm.sha(path.read_bytes())

    def test_the_archive_holds_the_package_and_the_whole_skill(self):
        measured = release.archive_info(self.archive)
        self.assertEqual((measured["package"], measured["version"]), (release.PACKAGE, self.version))
        self.assertEqual(set(measured["files"]), {
            "CHANGELOG.md", "LICENSE", "README.md", "extension.js", "package.json",
            *(f"skills/qrcode-barcode-scanner/{name}" for name in ("LICENSE", "README.md", "SKILL.md", "references/report.md", "scripts/scan.mjs"))})

    def test_stage_is_what_npm_packs(self):
        folder = self.directory / "package"
        release.stage(folder)
        self.assertEqual({path.relative_to(folder).as_posix() for path in folder.rglob("*") if path.is_file()}, set(release.sources()))
        with self.assertRaises(FileExistsError):
            release.stage(folder)

    def test_manifests_that_may_not_be_published(self):
        root = self.source_copy()
        self.assertEqual(release.metadata(root)["version"], self.version)
        path = root / release.FOLDER / "package.json"
        original = path.read_text()
        for message, change in {
            "wrong package name": lambda package: package.update(name="@qrcode-ai-com/other"),
            "release SemVer": lambda package: package.update(version="1.0"),
            "pi-package keyword": lambda package: package.update(keywords=["qr-code"]),
            "load the extension and the skill": lambda package: package.update(pi={"skills": ["./skills"]}),
            "gallery show the picture and the film": lambda package: package["pi"].pop("video"),
            "the picture and the film": lambda package: package["pi"].update(video="https://www.youtube.com/watch?v=VS0ejJbG1rA"),
            "pinned to an exact version": lambda package: package["dependencies"].update({release.SERVER: "^" + package["dependencies"][release.SERVER]}),
            "the one dependency": lambda package: package["dependencies"].update({"left-pad": "1.3.0"}),
            "runs no script": lambda package: package.update(scripts={"postinstall": "node other.js"}),
            "wrong license": lambda package: package.update(license="ISC"),
            "wrong source repository": lambda package: package["repository"].update(url="git+https://github.com/someone/else.git"),
            "with provenance": lambda package: package.update(publishConfig={"access": "public", "provenance": False}),
            "first entry of CHANGELOG.md": lambda package: package.update(version="99.0.0"),
        }.items():
            package = json.loads(original)
            change(package)
            path.write_text(json.dumps(package))
            with self.subTest(message), self.assertRaisesRegex(ValueError, message):
                release.metadata(root)
        path.write_text(original)
        (root / release.FOLDER / "LICENSE").write_text("other")
        with self.assertRaisesRegex(ValueError, "license differs"):
            release.metadata(root)

    def test_archive_substitutions(self):
        def replace(target, data):
            return lambda name, member, original: data if name == target else original

        def link(name, member, data):
            if name == "README.md":
                member.type, member.linkname, data = tarfile.SYMTYPE, "../../outside", b""
            return data

        def traverse(name, member, data):
            if name == "README.md":
                member.name = "package/../../README.md"
            return data

        def executable(name, member, data):
            member.mode = 0o755
            return data

        skill = "skills/qrcode-barcode-scanner/SKILL.md"
        for message, changes in (
            ("extension.js is not the reviewed source bytes", {"change": replace("extension.js", b"changed")}),
            (f"{skill} is not the reviewed source bytes", {"change": replace(skill, b"changed")}),
            ("empty or too large", {"change": replace("extension.js", b"")}),
            ("link or non-regular", {"change": link}),
            ("unexpected or duplicate", {"change": traverse}),
            ("unexpected or duplicate", {"extra": [("token.txt", b"x")]}),
            ("unexpected or duplicate", {"extra": [("extension.js", b"twice")]}),
            ("unexpected mode", {"change": executable}),
            (f"archive lacks .*{skill}", {"without": [skill]}),
        ):
            with self.subTest(message=message), self.assertRaisesRegex(ValueError, message):
                release.archive_info(self.make_archive(**changes))

    def test_archive_operand_refuses_link_directory_relative_and_another_version(self):
        folder = self.directory / "links"
        folder.mkdir()
        link = folder / self.name
        link.symlink_to(self.archive)
        for path in (link, folder, Path("npm-pi/file.tgz")):
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "absolute regular"):
                release.archive_info(path)
        other = folder / "qrcode-ai-com-pi-qrcode-barcode-scanner-99.0.0.tgz"
        shutil.copyfile(self.archive, other)
        with self.assertRaisesRegex(ValueError, "not the archive of this version"):
            release.archive_info(other)

    def test_independent_tag(self):
        for ref in (f"refs/tags/pi-v{self.version}", "refs/heads/rehearsal"):
            self.assertEqual(release.gate(ref)["version"], self.version)
        for ref in (f"refs/tags/v{self.version}", f"refs/tags/agents-v{self.version}", "refs/tags/pi-v999.0.0", f"refs/tags/pi-v{self.version}-wrong"):
            with self.subTest(ref=ref), self.assertRaisesRegex(ValueError, "the version of the package"):
                release.gate(ref)

    @staticmethod
    def github(name="npm-pi", tags="pi-v*", kind="tag"):
        environment = {"name": name, "deployment_branch_policy": {"protected_branches": False, "custom_branch_policies": True}, "protection_rules": [{"type": "required_reviewers", "reviewers": [{"type": "User", "reviewer": {"id": 20891897, "login": "ThibautMelen"}}]}]}
        policies = {"total_count": 1, "branch_policies": [{"name": tags, "type": kind}]}
        return lambda url: json.dumps(policies if url.endswith("deployment-branch-policies") else environment).encode()

    def test_only_the_canonical_tag_requests_publication(self):
        tag = f"refs/tags/pi-v{self.version}"
        context = {"GITHUB_REPOSITORY": release.npm.REPOSITORY, "GITHUB_REPOSITORY_ID": release.npm.REPOSITORY_ID}
        never = lambda url: self.fail("no environment lookup is due")
        for ref, event, mode in ((tag, "workflow_dispatch", "inspect"), ("refs/heads/rehearsal", "workflow_dispatch", "publish"), ("refs/pull/1/merge", "pull_request", "inspect")):
            self.assertFalse(release.publishing_preflight(ref, event, mode, {}, never))
        for fork in ({}, {**context, "GITHUB_REPOSITORY": "someone/qrcode-barcode-scanner-rust"}, {**context, "GITHUB_REPOSITORY_ID": "1"}):
            with self.subTest(fork=fork), self.assertRaises(ValueError):
                release.publishing_preflight(tag, "push", "inspect", fork, never)
        self.assertTrue(release.publishing_preflight(tag, "push", "inspect", context, self.github()))
        self.assertTrue(release.publishing_preflight(tag, "workflow_dispatch", "publish", context, self.github()))
        for label, get in {"another environment": self.github(name="npm-agents"), "engine tags": self.github(tags="v*"), "a branch": self.github(kind="branch")}.items():
            with self.subTest(label), self.assertRaises(ValueError):
                release.publishing_preflight(tag, "push", "inspect", context, get)

    def test_receipt_bound_to_archive_and_source(self):
        receipt, digest = self.receipt()
        record = self.directory / "record"
        release.inspect(self.archive, receipt, digest, record)
        self.assertEqual(record.read_text(), f"{release.npm.sha(self.archive.read_bytes())}  {self.archive}\n")
        with self.assertRaisesRegex(ValueError, "producer receipt digest"):
            release.inspect(self.archive, receipt, "a" * 64)
        value = json.loads(receipt.read_text())
        release.npm.write_json(receipt, {**value, "sourceRevision": "0" * 40})
        with self.assertRaisesRegex(ValueError, "changed after inspection"):
            release.inspect(self.archive, receipt, release.npm.sha(receipt.read_bytes()))

    def test_missing_present_and_different_versions(self):
        measured = release.archive_info(self.archive)

        def served(**changes):
            dist = {"integrity": measured["archiveIntegrity"], "tarball": f"https://registry.npmjs.org/{release.PACKAGE}/-/{release.PACKAGE.split('/')[1]}-{self.version}.tgz", **changes}
            return lambda url: self.archive.read_bytes() if url.endswith(".tgz") else json.dumps({"name": release.PACKAGE, "version": self.version, "dist": dist}).encode()

        def absent(url):
            raise urllib.error.HTTPError(url, 404, "fixture", {}, io.BytesIO())

        out = self.directory / "publication.json"
        probe = lambda get: release.npm.registry_probe(self.archive, out, get=get, info=release.archive_info)
        self.assertEqual(probe(absent), "missing")
        self.assertEqual(probe(served()), "present")
        self.assertIs(json.loads(out.read_text())["oidcUploadExercised"], False)
        with self.assertRaisesRegex(ValueError, "never overwrite"):
            probe(served(integrity="sha512-other"))

    def test_pi_takes_the_qualified_archive_or_the_public_version(self):
        receipt, digest = self.receipt()
        integrity = release.archive_info(self.archive)["archiveIntegrity"]
        for registry in (False, True):
            for installed, refusal in (("same", None), ("other bytes", "other bytes"), ("elsewhere", "another source")):
                with self.subTest(registry=registry, installed=installed):
                    commands, original = [], release.subprocess.run

                    def run(command, **options):
                        if command[0] != "node":  # the git call of the receipt check
                            return original(command, **options)
                        commands.append(command)
                        self.assertIs(options["check"], True)
                        self.assertFalse(Path(options["cwd"]).is_relative_to(release.ROOT))
                        self.assertFalse({"NODE_AUTH_TOKEN", "NPM_TOKEN"} & set(options["env"]))
                        source = "elsewhere" if installed == "elsewhere" else "registry" if registry else "archive"
                        value = {"outcome": "PASS", "installSource": source, "version": self.version, "integrity": "sha512-other" if installed == "other bytes" else integrity}
                        (Path(command[command.index("--out") + 1]) / "pi-host.json").write_text(json.dumps(value))
                        return SimpleNamespace(returncode=0)

                    out = self.directory / f"consumer-{registry}-{installed}"
                    with patch.object(release.subprocess, "run", run), patch.dict(os.environ, {"NPM_TOKEN": "fixture"}):
                        if refusal is None:
                            release.consume(self.archive, receipt, digest, out, registry)
                        else:
                            with self.assertRaisesRegex(ValueError, refusal):
                                release.consume(self.archive, receipt, digest, out, registry)
                    self.assertEqual(commands[0][2:4], ["--version", self.version] if registry else ["--archive", str(self.archive)])


if __name__ == "__main__":
    unittest.main()
