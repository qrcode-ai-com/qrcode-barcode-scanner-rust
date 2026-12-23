#!/usr/bin/env python3
"""Negative release witnesses; no network, npm credentials or publication."""

import base64
import importlib.util
import io
import json
import os
import re
import shutil
import tarfile
import tempfile
import unittest
import urllib.error
import urllib.parse
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("mcp_release", Path(__file__).with_name("mcp-release.py"))
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)


class ReleaseBoundaries(unittest.TestCase):
    def test_spent_anonymous_quota_says_to_rerun(self):
        def refused(remaining):
            error = urllib.error.HTTPError("https://api.github.com/x", 403, "refused", {"x-ratelimit-remaining": remaining}, None)
            return patch.object(release.urllib.request, "build_opener", lambda *_: SimpleNamespace(open=lambda *_, **__: (_ for _ in ()).throw(error)))
        with refused("0"), self.assertRaisesRegex(ValueError, "rerun the failed jobs"):
            release.fetch("https://api.github.com/x")
        with refused("12"), self.assertRaises(urllib.error.HTTPError):
            release.fetch("https://api.github.com/x")

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="qrscan-mcp-release-tests-")
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name)
        self.archive = self.directory / "mcp.tgz"
        self.make_archive()

    def make_archive(self, change=None):
        with tarfile.open(self.archive, "w:gz") as archive:
            for name in release.FILES:
                data = (release.ROOT / "integrations/mcp" / name).read_bytes()
                member = tarfile.TarInfo("package/" + name)
                member.size = len(data)
                member.mode = 0o755 if name == "src/cli.mjs" else 0o644
                if change:
                    data = change(name, member, data)
                    member.size = len(data)
                archive.addfile(member, io.BytesIO(data) if member.isfile() else None)

    def source_copy(self):
        root = self.directory / "source"
        shutil.copytree(release.ROOT / "integrations/mcp", root / "integrations/mcp")
        shutil.copyfile(release.ROOT / "LICENSE", root / "LICENSE")
        return root

    def test_exact_archive(self):
        value = release.archive_info(self.archive)
        self.assertEqual(value["package"], release.PACKAGE)
        self.assertEqual(value["engine"]["version"], "0.14.1")
        self.assertEqual(set(value["files"]), set(release.FILES))

    def test_product_links_precede_installation(self):
        readme = (release.ROOT / "integrations/mcp/README.md").read_text()
        introduction = readme.split("\n## Install\n", 1)[0]
        links = re.findall(r"\]\((https://qrcode-ai\.com/[^)]+)\)", introduction)
        self.assertEqual(links, [
            "https://qrcode-ai.com/en-US/qr-code-scanner",
            "https://qrcode-ai.com/en-US/barcode-scanner",
            "https://qrcode-ai.com/en-US/qr-code-scanner/mcp",
            "https://qrcode-ai.com/en-US/barcode-scanner/mcp",
            "https://qrcode-ai.com/en-US/qr-code-generator",
            "https://qrcode-ai.com/en-US/barcode-generator",
        ])

    def test_install_examples_use_the_candidate_version(self):
        readme = (release.ROOT / "integrations/mcp/README.md").read_text()
        versions = re.findall(r"@qrcode-ai-com/qrcode-barcode-scanner-mcp@(\d+\.\d+\.\d+)", readme)
        self.assertGreaterEqual(len(versions), 2)
        self.assertEqual(set(versions), {release.metadata()["version"]})

    def test_install_buttons_use_the_candidate_version(self):
        version = release.metadata()["version"]
        path = Path("integrations/mcp/README.md")
        readme = (release.ROOT / path).read_text()
        self.assertEqual(release.button_versions(readme), {"cursor": version, "vscode": version})
        root = self.source_copy()
        for label, changed in {
            "buttons of another version": re.sub(r"\((https://(?:cursor\.com|vscode\.dev)/[^)]+)\)", lambda match: f"({self.other_launch(match[1])})", readme),
            "no VS Code button": re.sub(r"\n\[!\[Add to VS Code\].*", "", readme),
        }.items():
            with self.subTest(label):
                self.assertNotEqual(changed, readme)
                (root / path).write_text(changed)
                with self.assertRaisesRegex(ValueError, "install buttons"):
                    release.metadata(root)

    def other_launch(self, address):
        parts = urllib.parse.urlsplit(address)
        key, value = urllib.parse.parse_qsl(parts.query)[0] if "vscode" in parts.netloc else urllib.parse.parse_qsl(parts.query)[1]
        package = f"{release.PACKAGE}@"
        swap = lambda text: re.sub(re.escape(package) + r"[0-9.]+", package + "0.3.7", text)
        if key == "config":
            value = base64.b64encode(swap(base64.b64decode(value).decode()).encode()).decode()
            return f"{address.split('?')[0]}?" + urllib.parse.urlencode({"name": "qrscan", "config": value})
        return f"{address.split('?')[0]}?" + urllib.parse.urlencode({"url": "vscode:mcp/install?" + urllib.parse.quote(swap(urllib.parse.unquote(value.split("?", 1)[1])))})

    def test_every_test_of_the_installed_server_runs_before_and_after_publication(self):
        receipt = self.directory / "receipt.json"
        release.write_json(receipt, release.archive_info(self.archive))
        tests = {path.name: path.read_bytes() for path in (release.ROOT / "integrations/mcp/test").glob("*-consumer.mjs") if path.name != "packed-consumer.mjs"}
        self.assertIn("workspace-consumer.mjs", tests)
        for registry in (False, True):
            with self.subTest(registry=registry):
                ran, original = [], release.subprocess.run

                def run(command, *positional, **options):
                    if command[0] == "git" or command[1:] == ["--version"]:
                        return original(command, *positional, **options)
                    cwd = options["cwd"]
                    self.assertIs(options["check"], True)
                    if "install" in command:
                        installed = cwd / "node_modules" / release.PACKAGE
                        for name in release.FILES:
                            (installed / name).parent.mkdir(parents=True, exist_ok=True)
                            (installed / name).write_bytes((release.ROOT / "integrations/mcp" / name).read_bytes())
                        manifest = self.manifest()
                        release.write_json(cwd / "package-lock.json", {"packages": {
                            f"node_modules/{release.ENGINE}": {"version": release.ENGINE_VERSION},
                            f"node_modules/{release.PACKAGE}": {"integrity": manifest["dist"]["integrity"], "resolved": manifest["dist"]["tarball"]}}})
                    else:
                        ran.append((cwd / command[1]).read_bytes())
                        for name in ("readme-example-receipt.json", "protocol-receipt.json", "modern-wire.json", "legacy-wire.json", "workspace-receipt.json"):
                            (cwd / name).write_text("{}")
                    return SimpleNamespace(stdout="{}", stderr="")

                out = self.directory / f"consumer-{registry}"
                with patch.object(release.subprocess, "run", run):
                    release.consume(self.archive, receipt, release.sha(receipt.read_bytes()), out, registry, None)
                self.assertCountEqual(ran, tests.values())
                self.assertTrue((out / "workspace-receipt.json").is_file())

    def test_archive_source_substitution(self):
        self.make_archive(lambda name, member, data: data + b"modified" if name == "src/server.mjs" else data)
        with self.assertRaisesRegex(ValueError, "reviewed source bytes"):
            release.archive_info(self.archive)

    def test_archive_symlink(self):
        def link(name, member, data):
            if name == "README.md":
                member.type, member.linkname = tarfile.SYMTYPE, "../../outside"
            return data
        self.make_archive(link)
        with self.assertRaisesRegex(ValueError, "link or non-regular"):
            release.archive_info(self.archive)

    def test_archive_traversal(self):
        def traverse(name, member, data):
            if name == "README.md":
                member.name = "package/../../README.md"
            return data
        self.make_archive(traverse)
        with self.assertRaisesRegex(ValueError, "unexpected or duplicate"):
            release.archive_info(self.archive)

    def test_archive_executable_mode(self):
        def mode(name, member, data):
            if name == "src/cli.mjs":
                member.mode = 0o644
            return data
        self.make_archive(mode)
        with self.assertRaisesRegex(ValueError, "unexpected mode"):
            release.archive_info(self.archive)

    def test_archive_operand_refuses_link_directory_relative(self):
        link = self.directory / "link.tgz"
        link.symlink_to(self.archive)
        for path in (link, self.directory, Path("npm-mcp/file.tgz")):
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "absolute regular"):
                release.archive_info(path)

    def test_archive_extra_member(self):
        with tarfile.open(self.archive, "r:gz") as archive:
            members = [(member, archive.extractfile(member).read()) for member in archive]
        with tarfile.open(self.archive, "w:gz") as archive:
            for member, data in members:
                archive.addfile(member, io.BytesIO(data))
            extra = tarfile.TarInfo("package/token.txt")
            archive.addfile(extra, io.BytesIO())
        with self.assertRaisesRegex(ValueError, "exactly eight"):
            release.archive_info(self.archive)

    def test_engine_pin_schema_and_registry_identity(self):
        root = self.source_copy()
        package_file = root / "integrations/mcp/package.json"
        original = package_file.read_bytes()
        package = json.loads(original)
        package["dependencies"][release.ENGINE] = "^0.14.1"
        package_file.write_text(json.dumps(package))
        with self.assertRaisesRegex(ValueError, "exact qualified pins"):
            release.metadata(root)
        package_file.write_bytes(original)
        server_file = root / "integrations/mcp/server.json"
        server = json.loads(server_file.read_text())
        def refused(message, change):
            changed = json.loads(json.dumps(server))
            change(changed, changed["packages"][0])
            server_file.write_text(json.dumps(changed))
            with self.subTest(message=message), self.assertRaisesRegex(ValueError, message):
                release.metadata(root)
        refused("registry npm package mismatch", lambda _, package: package.update(version="999.0.0"))
        refused("registry npm package mismatch", lambda listing, package: listing["packages"].append(package))
        refused("environment variables differ", lambda _, package: package.pop("environmentVariables"))
        refused("environment variables differ", lambda _, package: package["environmentVariables"].append({"name": "QRSCAN_MCP_OTHER"}))
        refused("needs a description", lambda _, package: package["environmentVariables"][0].pop("description"))
        refused("leave isRequired and isSecret out", lambda _, package: package["environmentVariables"][0].update(isRequired=False))
        refused("1 to 100 characters", lambda listing, _: listing.update(description="x" * 101))

    def test_independent_tag(self):
        version = release.metadata()["version"]
        self.assertEqual(release.gate(f"refs/tags/agents-v{version}")["version"], version)
        self.assertEqual(release.gate("refs/heads/rehearsal")["version"], version)
        for ref in ("refs/tags/v0.14.1", "refs/tags/agents-v999.0.0", f"refs/tags/agents-v{version}-wrong"):
            with self.subTest(ref=ref), self.assertRaisesRegex(ValueError, "independent adapter version"):
                release.gate(ref)

    @staticmethod
    def environment():
        return {"name": "npm-agents", "deployment_branch_policy": {"protected_branches": False, "custom_branch_policies": True}, "protection_rules": [{"type": "required_reviewers", "reviewers": [{"type": "User", "reviewer": {"id": 20891897, "login": "ThibautMelen"}}]}]}

    @staticmethod
    def policies():
        return {"total_count": 1, "branch_policies": [{"name": "agents-v*", "type": "tag"}]}

    def test_protected_environment(self):
        requested = []
        def get(url):
            requested.append(url)
            return json.dumps(self.policies() if url.endswith("deployment-branch-policies") else self.environment()).encode()
        self.assertEqual(release.protected_environment(get)["tagPolicy"], "agents-v*")
        # The repository answers at its current name; the API redirects the old name, and the
        # readback refuses redirects, so a stale name fails every tag.
        base = "https://api.github.com/repos/qrcode-ai-com/qrcode-barcode-scanner-rust/environments/npm-agents"
        self.assertEqual(requested, [base, base + "/deployment-branch-policies"])

    def test_fork_and_same_name_replacement_cannot_reach_environment_lookup(self):
        version = release.metadata()["version"]
        for context in ({}, {"GITHUB_REPOSITORY": "someone/qrcode-barcode-scanner", "GITHUB_REPOSITORY_ID": "1"}, {"GITHUB_REPOSITORY": release.REPOSITORY, "GITHUB_REPOSITORY_ID": "1"},
                        {"GITHUB_REPOSITORY": "qrcode-ai-com/qrcode-barcode-scanner", "GITHUB_REPOSITORY_ID": release.REPOSITORY_ID}):
            with self.subTest(context=context), self.assertRaises(ValueError):
                release.publishing_preflight(f"refs/tags/agents-v{version}", "push", "inspect", context, lambda url: self.fail("fork must be rejected before any canonical-environment lookup"))

    def test_branch_or_manual_inspection_never_requests_publication(self):
        version = release.metadata()["version"]
        for ref in ("refs/heads/rehearsal", f"refs/tags/agents-v{version}"):
            self.assertFalse(release.publishing_preflight(ref, "workflow_dispatch", "inspect", {}, lambda url: self.fail("inspection must not look up an environment")))

    def test_canonical_publish_requires_real_environment(self):
        version = release.metadata()["version"]
        context = {"GITHUB_REPOSITORY": release.REPOSITORY, "GITHUB_REPOSITORY_ID": release.REPOSITORY_ID}
        def get(url):
            return json.dumps(self.policies() if url.endswith("deployment-branch-policies") else self.environment()).encode()
        self.assertTrue(release.publishing_preflight(f"refs/tags/agents-v{version}", "push", "inspect", context, get))
        self.assertTrue(release.publishing_preflight(f"refs/tags/agents-v{version}", "workflow_dispatch", "publish", context, get))

    def test_missing_or_unprotected_environment(self):
        for mutate in (lambda item: item.update(name="other"), lambda item: item.update(protection_rules=[]), lambda item: item.update(deployment_branch_policy=None), lambda item: item["protection_rules"][0].update(reviewers=[])):
            environment = self.environment()
            mutate(environment)
            def get(url, environment=environment):
                return json.dumps(self.policies() if url.endswith("deployment-branch-policies") else environment).encode()
            with self.subTest(environment=environment), self.assertRaises(ValueError):
                release.protected_environment(get)

    def test_branch_or_wildcard_environment_is_refused(self):
        for policy in ({"name": "agents-v*", "type": "branch"}, {"name": "*", "type": "tag"}, {"name": "v*", "type": "tag"}):
            def get(url, policy=policy):
                return json.dumps({"total_count": 1, "branch_policies": [policy]} if url.endswith("deployment-branch-policies") else self.environment()).encode()
            with self.subTest(policy=policy), self.assertRaisesRegex(ValueError, "agents-v\\* tags only"):
                release.protected_environment(get)

    def test_receipt_bound_to_archive_and_source(self):
        receipt = self.directory / "receipt.json"
        release.write_json(receipt, release.archive_info(self.archive))
        expected = release.sha(receipt.read_bytes())
        record = self.directory / "record"
        release.inspect(self.archive, receipt, expected, record)
        self.assertEqual(record.read_text(), f"{release.sha(self.archive.read_bytes())}  {self.archive}\n")
        with self.assertRaisesRegex(ValueError, "producer receipt digest"):
            release.inspect(self.archive, receipt, "a" * 64)
        value = json.loads(receipt.read_text())
        value["sourceRevision"] = "f" * 40
        release.write_json(receipt, value)
        with self.assertRaisesRegex(ValueError, "changed after inspection"):
            release.inspect(self.archive, receipt, release.sha(receipt.read_bytes()))

    def manifest(self):
        measured = release.archive_info(self.archive)
        version = measured["version"]
        return {"name": release.PACKAGE, "version": version, "dist": {"integrity": measured["archiveIntegrity"], "tarball": f"https://registry.npmjs.org/{release.PACKAGE}/-/qrcode-barcode-scanner-mcp-{version}.tgz"}}

    def getter(self, manifest):
        return lambda url: self.archive.read_bytes() if url.endswith(".tgz") else json.dumps(manifest).encode()

    def test_existing_public_bytes_are_not_an_oidc_upload(self):
        out = self.directory / "public.json"
        self.assertEqual(release.registry_probe(self.archive, out, get=self.getter(self.manifest())), "present")
        result = json.loads(out.read_text())
        self.assertEqual(result["outcome"], "EXISTING_MATCH_NO_UPLOAD")
        self.assertIs(result["oidcUploadExercised"], False)

    def test_existing_different_bytes_refused(self):
        manifest = self.manifest()
        manifest["dist"]["integrity"] = "sha512-wrong"
        with self.assertRaisesRegex(ValueError, "different integrity"):
            release.registry_probe(self.archive, self.directory / "out", get=self.getter(manifest))

    def test_missing_vs_failed_registry(self):
        for status in (401, 403, 429, 500):
            def fail(url, status=status):
                raise urllib.error.HTTPError(url, status, "fixture", {}, io.BytesIO())
            with self.subTest(status=status), self.assertRaises(urllib.error.HTTPError):
                release.registry_probe(self.archive, self.directory / "out", get=fail)
        def missing(url):
            raise urllib.error.HTTPError(url, 404, "fixture", {}, io.BytesIO())
        out = self.directory / "missing.json"
        self.assertEqual(release.registry_probe(self.archive, out, get=missing), "missing")
        self.assertIs(json.loads(out.read_text())["oidcUploadExercised"], False)

    def test_registry_cannot_redirect_tarball_elsewhere(self):
        manifest = self.manifest()
        manifest["dist"]["tarball"] = "https://example.com/attacker.tgz"
        with self.assertRaisesRegex(ValueError, "tarball URL"):
            release.registry_probe(self.archive, self.directory / "out", get=self.getter(manifest))

    def test_new_upload_requires_oidc_no_static_token_and_provenance(self):
        manifest = self.manifest()
        get = self.getter(manifest)
        with patch.dict(os.environ, {}, clear=True), self.assertRaisesRegex(ValueError, "GitHub OIDC job"):
            release.registry_probe(self.archive, self.directory / "out", True, get)
        identity = {"ACTIONS_ID_TOKEN_REQUEST_URL": "fixture", "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "fixture"}
        with patch.dict(os.environ, identity, clear=True), self.assertRaisesRegex(ValueError, "provenance"):
            release.registry_probe(self.archive, self.directory / "out", True, get)
        manifest["dist"]["attestations"] = {"provenance": {"predicateType": "https://slsa.dev/provenance/v1"}}
        with patch.dict(os.environ, identity, clear=True):
            release.registry_probe(self.archive, self.directory / "uploaded.json", True, self.getter(manifest))
        with patch.dict(os.environ, {**identity, "NODE_AUTH_TOKEN": "fixture"}, clear=True), self.assertRaisesRegex(ValueError, "static npm credentials"):
            release.registry_probe(self.archive, self.directory / "out", True, self.getter(manifest))

    def test_accepted_upload_can_become_visible_after_old_deadline(self):
        elapsed = 0
        attempts = []
        manifest = self.manifest()
        manifest["dist"]["attestations"] = {"provenance": {"predicateType": "https://slsa.dev/provenance/v1"}}
        published = self.getter(manifest)

        def get(url):
            if not url.endswith(".tgz"):
                attempts.append(elapsed)
                if elapsed < 90:
                    raise urllib.error.HTTPError(url, 404, "fixture", {}, io.BytesIO())
            return published(url)

        def sleep(seconds):
            nonlocal elapsed
            elapsed += seconds

        out = self.directory / "public.json"
        said = []
        identity = {"ACTIONS_ID_TOKEN_REQUEST_URL": "fixture", "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "fixture"}
        with patch.dict(os.environ, identity, clear=True):
            self.assertEqual(release.registry_after_upload(self.archive, out, get=get, clock=lambda: elapsed, sleep=sleep, say=said.append), "present")
        self.assertEqual(attempts, list(range(0, 91, 10)))
        self.assertEqual(json.loads(out.read_text())["outcome"], "PUBLISHED_OIDC_AND_PUBLIC_BYTES")
        version = json.loads((release.ROOT / "integrations/mcp/package.json").read_text())["version"]
        self.assertEqual(said, [f"{release.PACKAGE}@{version} is not served by npm yet; read again every 10 s, {minutes} minute(s) left" for minutes in (15, 14)])

    def test_accepted_upload_waits_for_its_archive_behind_a_public_manifest(self):
        elapsed = 0
        manifest = self.manifest()
        manifest["dist"]["attestations"] = {"provenance": {"predicateType": "https://slsa.dev/provenance/v1"}}
        published = self.getter(manifest)

        def get(url):
            if url.endswith(".tgz") and elapsed < 40:
                raise urllib.error.HTTPError(url, 404, "fixture", {}, io.BytesIO())
            return published(url)

        def sleep(seconds):
            nonlocal elapsed
            elapsed += seconds

        out = self.directory / "public.json"
        said = []
        identity = {"ACTIONS_ID_TOKEN_REQUEST_URL": "fixture", "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "fixture"}
        with patch.dict(os.environ, identity, clear=True):
            self.assertEqual(release.registry_after_upload(self.archive, out, get=get, clock=lambda: elapsed, sleep=sleep, say=said.append), "present")
        self.assertEqual(elapsed, 40)
        self.assertEqual(json.loads(out.read_text())["outcome"], "PUBLISHED_OIDC_AND_PUBLIC_BYTES")
        self.assertEqual(len(said), 1)
        self.assertRegex(said[0], "^the archive of .* is not served by npm yet")
        # A version that was public before this run has no upload to wait for.
        elapsed = 0
        with self.assertRaisesRegex(urllib.error.HTTPError, "404"):
            release.registry_probe(self.archive, self.directory / "before.json", get=get)

    def test_accepted_upload_grace_expires_without_a_success_receipt(self):
        elapsed = 0
        attempts = []

        def get(url):
            attempts.append(elapsed)
            raise urllib.error.HTTPError(url, 404, "fixture", {}, io.BytesIO())

        def sleep(seconds):
            nonlocal elapsed
            elapsed += seconds

        out = self.directory / "public.json"
        said = []

        def say(line):
            said.append((elapsed, line))

        identity = {"ACTIONS_ID_TOKEN_REQUEST_URL": "fixture", "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "fixture"}
        with patch.dict(os.environ, identity, clear=True), self.assertRaisesRegex(ValueError, "npm accepted.*15 minutes"):
            release.registry_after_upload(self.archive, out, get=get, clock=lambda: elapsed, sleep=sleep, say=say)
        self.assertEqual(attempts, list(range(0, 900, 10)))
        self.assertEqual(elapsed, 900)
        self.assertEqual(release.READBACK_SECONDS, 900)
        self.assertEqual([at for at, _ in said], list(range(0, 900, 60)))
        self.assertEqual([re.search(r", (\d+) minute\(s\) left$", line)[1] for _, line in said], [str(m) for m in range(15, 0, -1)])
        self.assertFalse(out.exists())

    def test_accepted_upload_readback_fails_immediately_on_inconsistent_evidence(self):
        wrong = self.manifest()
        wrong["dist"]["integrity"] = "sha512-wrong"
        valid = self.manifest()
        valid["dist"]["attestations"] = {"provenance": {"predicateType": "https://slsa.dev/provenance/v1"}}

        def changed_tarball(url):
            return b"wrong archive" if url.endswith(".tgz") else json.dumps(valid).encode()

        def server_error(url):
            raise urllib.error.HTTPError(url, 503, "fixture", {}, io.BytesIO())

        identity = {"ACTIONS_ID_TOKEN_REQUEST_URL": "fixture", "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "fixture"}
        for get, error, message in (
            (self.getter(wrong), ValueError, "different integrity"),
            (self.getter(self.manifest()), ValueError, "provenance"),
            (changed_tarball, ValueError, "public registry tarball differs"),
            (server_error, urllib.error.HTTPError, "503"),
        ):
            with self.subTest(message=message), patch.dict(os.environ, identity, clear=True), self.assertRaisesRegex(error, message):
                release.registry_after_upload(self.archive, self.directory / "out", get=get, clock=lambda: 0, sleep=lambda _: self.fail("inconsistent evidence must fail without waiting"), say=lambda _: self.fail("inconsistent evidence is not a pending version"))


if __name__ == "__main__":
    unittest.main()
