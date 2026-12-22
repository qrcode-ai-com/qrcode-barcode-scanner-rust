#!/usr/bin/env python3
"""Negative release witnesses for the automation packages; no network, npm credentials or publication."""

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

SPEC = importlib.util.spec_from_file_location("automation_release", Path(__file__).with_name("automation-release.py"))
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)
IDENTITY = {"ACTIONS_ID_TOKEN_REQUEST_URL": "fixture", "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "fixture"}
PROVENANCE = {"provenance": {"predicateType": "https://slsa.dev/provenance/v1"}}


class ReleaseBoundaries(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="qrscan-automation-release-tests-")
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name).resolve()
        self.shared = release.metadata()
        self.archives = {host: self.make_archive(host) for host in release.PACKAGES}

    def make_archive(self, host, change=None, extra=()):
        """The archive of HOST with its reviewed files; what a build writes is replaced by a marker."""
        spec, folder = release.PACKAGES[host], release.ROOT / "integrations" / host
        contents = {name: (folder / path).read_bytes() for name, path in spec["source"].items()}
        contents |= {name: json.dumps(json.loads((folder / path).read_text())).encode() for name, path in spec["data"].items()}
        contents |= {name: f"built {name}".encode() for name in spec["built"]}
        if host == "activepieces":
            contents["package.json"] = json.dumps(release.bundled_manifest(release.manifest(host))).encode()
        archive = self.directory / release.archive_name(host, self.shared["version"])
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
        for host in release.PACKAGES:
            shutil.copytree(release.ROOT / "integrations" / host, root / "integrations" / host, ignore=shutil.ignore_patterns("node_modules", "dist", "build"))
        shutil.copyfile(release.ROOT / "LICENSE", root / "LICENSE")
        return root

    def receipt(self):
        path = self.directory / "receipt.json"
        release.npm.write_json(path, release.release_info(list(self.archives.values())))
        return path, release.npm.sha(path.read_bytes())

    def test_exact_archives(self):
        value = release.release_info(list(self.archives.values()))
        self.assertEqual([item["host"] for item in value["packages"]], ["activepieces", "n8n", "node-red"])
        for item in value["packages"]:
            spec = release.PACKAGES[item["host"]]
            self.assertEqual((item["package"], item["version"], item["engine"]), (spec["name"], self.shared["version"], self.shared["engine"]))
            self.assertEqual(set(item["files"]), {*spec["source"], *spec["data"], *spec["built"]})

    def test_every_listed_name_is_the_name_of_its_manifest(self):
        self.assertEqual({host: release.manifest(host)["name"] for host in release.PACKAGES}, {host: spec["name"] for host, spec in release.PACKAGES.items()})
        self.assertEqual(release.archive_name("n8n", "1.2.3"), "qrcode-ai-com-n8n-nodes-qrcode-barcode-scanner-1.2.3.tgz")

    def test_manifests_that_may_not_be_published(self):
        root = self.source_copy()
        self.assertEqual(release.metadata(root), self.shared)
        cases = {
            "one version": ("node-red", lambda package: package.update(version="99.0.0")),
            "one engine": ("activepieces", lambda package: package["dependencies"].update({release.ENGINE: "99.0.0"})),
            "exact version": ("n8n", lambda package: package["dependencies"].update({release.ENGINE: "^" + self.shared["engine"]})),
            "one runtime dependency": ("n8n", lambda package: package["dependencies"].update({"left-pad": "1.3.0"})),
            "at installation": ("node-red", lambda package: package["scripts"].update(postinstall="node other.js")),
            "wrong source repository": ("n8n", lambda package: package["repository"].update(url="git+https://github.com/qrcode-ai-com/qrcode-barcode-scanner.git")),
            "with provenance": ("activepieces", lambda package: package.update(publishConfig={"access": "public", "provenance": False})),
            "wrong package name": ("activepieces", lambda package: package.update(name="@qrcode-ai-com/other")),
        }
        for message, (host, change) in cases.items():
            path = root / "integrations" / host / "package.json"
            original = path.read_bytes()
            package = json.loads(original)
            change(package)
            path.write_text(json.dumps(package))
            if host != "activepieces" and message == "one version":
                lock = root / "integrations" / host / "package-lock.json"
                value = json.loads(lock.read_text())
                value["version"] = value["packages"][""]["version"] = package["version"]
                lock.write_text(json.dumps(value))
            with self.subTest(message), self.assertRaisesRegex(ValueError, message):
                release.metadata(root)
            path.write_bytes(original)
            shutil.copyfile(release.ROOT / "integrations/node-red/package-lock.json", root / "integrations/node-red/package-lock.json")
        lock = root / "integrations/n8n/package-lock.json"
        lock.write_text(lock.read_text().replace(f'"version": "{self.shared["version"]}"', '"version": "99.0.0"', 1))
        with self.assertRaisesRegex(ValueError, "package-lock.json names another version"):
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

        node = f"{release.NODE}QrcodeBarcodeScanner.node"
        for message, host, change, extra in (
            ("nodes/scan.js is not the reviewed source bytes", "node-red", replace("nodes/scan.js", b"changed"), ()),
            ("differs from the reviewed source", "n8n", replace(f"{node}.json", b"{}"), ()),
            ("not the reviewed manifest", "activepieces", replace("package.json", b'{"scripts": {"postinstall": "node other.js"}}'), ()),
            ("empty or too large", "activepieces", replace("src/index.js", b""), ()),
            ("link or non-regular", "node-red", link, ()),
            ("unexpected or duplicate", "node-red", traverse, ()),
            ("unexpected or duplicate", "n8n", None, [("token.txt", b"x")]),
            ("unexpected or duplicate", "activepieces", None, [("src/index.js", b"twice")]),
            ("unexpected mode", "n8n", executable, ()),
        ):
            with self.subTest(message=message, host=host), self.assertRaisesRegex(ValueError, message):
                release.archive_info(self.make_archive(host, change, extra))
            self.make_archive(host)

    def test_archive_lacking_a_file(self):
        path = self.archives["n8n"]
        with tarfile.open(path, "r:gz") as tar:
            members = [(member, tar.extractfile(member).read()) for member in tar]
        with tarfile.open(path, "w:gz") as tar:
            for member, data in members:
                if not member.name.endswith("scanCore.js"):
                    tar.addfile(member, io.BytesIO(data))
        with self.assertRaisesRegex(ValueError, "archive lacks .*scanCore.js"):
            release.archive_info(path)

    def test_archive_operand_refuses_link_directory_relative_and_another_version(self):
        folder = self.directory / "links"
        folder.mkdir()
        link = folder / self.archives["n8n"].name
        link.symlink_to(self.archives["n8n"])
        for path in (link, folder, Path("npm-automation/file.tgz")):
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "absolute regular"):
                release.archive_info(path)
        other = folder / release.archive_name("n8n", "99.0.0")
        shutil.copyfile(self.archives["n8n"], other)
        with self.assertRaisesRegex(ValueError, "not an archive of this version"):
            release.archive_info(other)

    def test_a_release_is_one_archive_per_host(self):
        archives = list(self.archives.values())
        for chosen in ([], archives[:2], [*archives, archives[0]]):
            with self.subTest(count=len(chosen)), self.assertRaisesRegex(ValueError, "exactly one archive"):
                release.release_info(chosen)

    def test_independent_tag(self):
        version = self.shared["version"]
        self.assertEqual(release.gate(f"refs/tags/automation-v{version}"), self.shared)
        self.assertEqual(release.gate("refs/heads/rehearsal"), self.shared)
        for ref in (f"refs/tags/v{version}", f"refs/tags/agents-v{version}", "refs/tags/automation-v999.0.0", f"refs/tags/automation-v{version}-wrong"):
            with self.subTest(ref=ref), self.assertRaisesRegex(ValueError, "the version of the three packages"):
                release.gate(ref)

    @staticmethod
    def github(name="npm-automation", tags="automation-v*", kind="tag"):
        environment = {"name": name, "deployment_branch_policy": {"protected_branches": False, "custom_branch_policies": True}, "protection_rules": [{"type": "required_reviewers", "reviewers": [{"type": "User", "reviewer": {"id": 20891897, "login": "ThibautMelen"}}]}]}
        policies = {"total_count": 1, "branch_policies": [{"name": tags, "type": kind}]}
        return lambda url: json.dumps(policies if url.endswith("deployment-branch-policies") else environment).encode()

    def test_protected_environment(self):
        requested, answer = [], self.github()
        self.assertEqual(release.protected_environment(lambda url: requested.append(url) or answer(url)), {"name": "npm-automation", "tagPolicy": "automation-v*", "requiredReviewer": "ThibautMelen"})
        base = "https://api.github.com/repos/qrcode-ai-com/qrcode-barcode-scanner-rust/environments/npm-automation"
        self.assertEqual(requested, [base, base + "/deployment-branch-policies"])
        for label, get in {"another environment": self.github(name="npm-agents"), "engine tags": self.github(tags="v*"), "adapter tags": self.github(tags="agents-v*"), "a branch": self.github(kind="branch")}.items():
            with self.subTest(label), self.assertRaises(ValueError):
                release.protected_environment(get)

    def test_only_the_canonical_tag_requests_publication(self):
        tag = f"refs/tags/automation-v{self.shared['version']}"
        context = {"GITHUB_REPOSITORY": release.npm.REPOSITORY, "GITHUB_REPOSITORY_ID": release.npm.REPOSITORY_ID}
        never = lambda url: self.fail("no environment lookup is due")
        for ref, event in ((tag, "workflow_dispatch"), ("refs/heads/rehearsal", "workflow_dispatch"), ("refs/pull/1/merge", "pull_request")):
            self.assertFalse(release.publishing_preflight(ref, event, "inspect", {}, never))
        self.assertFalse(release.publishing_preflight("refs/heads/rehearsal", "workflow_dispatch", "publish", {}, never))
        for fork in ({}, {"GITHUB_REPOSITORY": "someone/qrcode-barcode-scanner-rust", "GITHUB_REPOSITORY_ID": "1"}, {**context, "GITHUB_REPOSITORY_ID": "1"}):
            with self.subTest(fork=fork), self.assertRaises(ValueError):
                release.publishing_preflight(tag, "push", "inspect", fork, never)
        self.assertTrue(release.publishing_preflight(tag, "push", "inspect", context, self.github()))
        self.assertTrue(release.publishing_preflight(tag, "workflow_dispatch", "publish", context, self.github()))
        with self.assertRaises(ValueError):
            release.publishing_preflight(tag, "push", "inspect", context, self.github(tags="*"))

    def test_receipt_bound_to_archives_and_source(self):
        archives = sorted(self.archives.values())
        receipt, digest = self.receipt()
        record = self.directory / "record"
        release.inspect(archives, receipt, digest, record)
        self.assertEqual(record.read_text(), "".join(f"{release.npm.sha(path.read_bytes())}  {path}\n" for path in archives))
        with self.assertRaisesRegex(ValueError, "producer receipt digest"):
            release.inspect(archives, receipt, "a" * 64)
        self.make_archive("activepieces", lambda name, member, data: b"other bundle" if name == "src/index.js" else data)
        with self.assertRaisesRegex(ValueError, "changed after inspection"):
            release.inspect(archives, receipt, digest)

    def served(self, host, **changes):
        """An npm registry that serves the archive of HOST, or what CHANGES says."""
        measured = release.archive_info(self.archives[host])
        name = measured["package"]
        dist = {"integrity": measured["archiveIntegrity"], "tarball": f"https://registry.npmjs.org/{name}/-/{name.split('/')[1]}-{measured['version']}.tgz", **changes}
        return lambda url: self.archives[host].read_bytes() if url.endswith(".tgz") else json.dumps({"name": name, "version": measured["version"], "dist": dist}).encode()

    @staticmethod
    def absent(url, status=404):
        raise urllib.error.HTTPError(url, status, "fixture", {}, io.BytesIO())

    def probe(self, host, get, uploaded=False):
        out = self.directory / "publication"
        answer = out / f"{self.archives[host].name.removesuffix('.tgz')}.json"
        original, waiting = release.npm.registry_probe, release.npm.registry_after_upload
        with patch.object(release.npm, "registry_probe", lambda *args, **options: original(*args, **{**options, "get": get})), \
                patch.object(release.npm, "registry_after_upload", lambda *args, **options: waiting(*args, **options, clock=lambda: 0, sleep=lambda _: self.fail("nothing to wait for"))):
            return release.registry(self.archives[host], out, uploaded), json.loads(answer.read_text())

    def test_missing_present_and_different_versions(self):
        for host in release.PACKAGES:
            with self.subTest(host=host):
                state, answer = self.probe(host, self.absent)
                self.assertEqual((state, answer["outcome"], answer["package"]), ("missing", "MISSING", release.PACKAGES[host]["name"]))
                state, answer = self.probe(host, self.served(host))
                self.assertEqual((state, answer["outcome"], answer["oidcUploadExercised"]), ("present", "EXISTING_MATCH_NO_UPLOAD", False))
                with self.assertRaisesRegex(ValueError, "never overwrite"):
                    self.probe(host, self.served(host, integrity="sha512-other"))
                with self.assertRaisesRegex(ValueError, "tarball URL"):
                    self.probe(host, self.served(host, tarball="https://example.com/other.tgz"))
                with self.assertRaises(urllib.error.HTTPError):
                    self.probe(host, lambda url: self.absent(url, 503))

    def test_new_upload_needs_oidc_no_static_token_and_provenance(self):
        for host in release.PACKAGES:
            with self.subTest(host=host):
                with patch.dict(os.environ, {}, clear=True), self.assertRaisesRegex(ValueError, "GitHub OIDC job"):
                    self.probe(host, self.served(host, attestations=PROVENANCE), True)
                with patch.dict(os.environ, {**IDENTITY, "NODE_AUTH_TOKEN": "fixture"}, clear=True), self.assertRaisesRegex(ValueError, "static npm credentials"):
                    self.probe(host, self.served(host, attestations=PROVENANCE), True)
                with patch.dict(os.environ, IDENTITY, clear=True):
                    with self.assertRaisesRegex(ValueError, "provenance"):
                        self.probe(host, self.served(host), True)
                    state, answer = self.probe(host, self.served(host, attestations=PROVENANCE), True)
                self.assertEqual((state, answer["outcome"]), ("present", "PUBLISHED_OIDC_AND_PUBLIC_BYTES"))

    def test_consumers_take_the_qualified_archives_or_the_public_versions(self):
        archives = sorted(self.archives.values())
        receipt, digest = self.receipt()
        measured = release.release_info(archives)
        for registry in (False, True):
            for installed in ("same", "other bytes", "another source"):
                with self.subTest(registry=registry, installed=installed):
                    commands, original = [], release.subprocess.run

                    def run(command, **options):
                        if command[0] != "node":  # the git call of the receipt check
                            return original(command, **options)
                        commands.append(command)
                        self.assertIs(options["check"], True)
                        self.assertFalse(Path(options["cwd"]).is_relative_to(release.ROOT))
                        self.assertFalse({"NODE_AUTH_TOKEN", "NPM_TOKEN"} & set(options["env"]))
                        packages = [{"host": item["host"], "version": item["version"], "integrity": "sha512-other" if installed == "other bytes" else item["archiveIntegrity"]} for item in measured["packages"]]
                        source = ("registry" if registry else "archive") if installed != "another source" else "elsewhere"
                        Path(command[command.index("--out") + 1]).write_text(json.dumps({"installSource": source, "packages": packages}))
                        return SimpleNamespace(returncode=0)

                    out = self.directory / f"consumer-{registry}-{installed}"
                    with patch.object(release.subprocess, "run", run), patch.dict(os.environ, {"NPM_TOKEN": "fixture"}):
                        if installed == "same":
                            release.consume(archives, receipt, digest, out, registry)
                        else:
                            with self.assertRaisesRegex(ValueError, "other bytes" if installed == "other bytes" else "another source"):
                                release.consume(archives, receipt, digest, out, registry)
                    self.assertEqual(len(commands), 1)
                    self.assertEqual("--registry" in commands[0], registry)
                    for host, archive in self.archives.items():
                        self.assertEqual(commands[0][commands[0].index(f"--{host}") + 1], str(archive))


if __name__ == "__main__":
    unittest.main()
