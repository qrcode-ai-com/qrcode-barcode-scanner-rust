#!/usr/bin/env python3
"""Negative release witnesses for the JSR package; no network, token or publication.

The staging itself is tested by distribution/jsr/stage-jsr-package.py --self-test, and the environment
and repository checks it shares with the MCP server in test-mcp-release.py.
"""

import contextlib
import importlib.util
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import urllib.error
import zipfile
from pathlib import Path
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("jsr_release", Path(__file__).with_name("jsr-release.py"))
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)
VERSION = release.jsr.VERSION


def refused(url, code=404):
    raise urllib.error.HTTPError(url, code, "fixture", {}, io.BytesIO())


class ReleaseBoundaries(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="qrscan-jsr-release-tests-")
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name).resolve()
        self.out = self.directory / "publication.json"
        wasm = b"\0asm\1\0\0\0"
        npm = {"package.json": json.dumps({"name": release.jsr.NPM, "version": VERSION, "license": release.jsr.LICENSE}).encode(),
               **{path: b"notices" for path in release.jsr.KEPT}, release.jsr.WASM: wasm, "report-types.d.ts": b"export type ScanReport = {};\n"}
        for stem in release.jsr.EXPORTS.values():
            npm[f"{stem}.js"] = npm[f"{stem}.d.ts"] = b"export {};\n"
        self.tarball = release.jsr.sample(npm)
        pins = (release.jsr.integrity(self.tarball), release.jsr.sha256(wasm))
        for name, value in zip(("INTEGRITY", "WASM_SHA256"), pins):
            patched = patch.object(release.jsr, name, value)
            patched.start()
            self.addCleanup(patched.stop)
        # `staged` binds the published pins when it is defined.
        patched = patch.object(release.jsr.staged, "__defaults__", pins)
        patched.start()
        self.addCleanup(patched.stop)
        self.folder = self.directory / "stage"
        with contextlib.redirect_stdout(io.StringIO()):
            self.digest = release.stage(self.folder, self.directory / "output", self.download)
        self.files = release.read(self.folder)

    def download(self):
        return self.tarball

    def served(self, signature="4579634569", **changes):
        """What jsr.io and its API answer once the version is public, with CHANGES to its listing."""
        manifest = {**release.listing(self.files), **changes}
        def get(url, limit=0):
            if url == release.API:
                return json.dumps({"version": VERSION, "rekorLogId": signature}).encode()
            if url.endswith("_meta.json"):
                return json.dumps({"manifest": manifest}).encode()
            return self.files[url.removeprefix(f"{release.PUBLIC}/{VERSION}/")]
        return get

    def test_the_stage_gives_its_digest_and_what_jsr_receives(self):
        self.assertEqual((self.directory / "output").read_text(), f"sha256={self.digest}\n")
        listed = release.listing(self.files)
        self.assertEqual(set(self.files) - {path[1:] for path in listed}, {"SOURCE.json"})
        self.assertEqual(listed["/NOTICE"], {"size": 7, "checksum": f"sha256-{release.npm.sha(b'notices')}"})

    def test_loading_leaves_no_compiled_file_beside_the_recipes(self):
        # check-packaging-recipes.py reads each file under distribution/jsr as text.
        for path in ("scripts/jsr-release.py", "scripts/mcp-release.py", "distribution/jsr/stage-jsr-package.py"):
            (self.directory / "tree" / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(release.ROOT / path, self.directory / "tree" / path)
        environment = {key: value for key, value in os.environ.items() if not key.startswith("PYTHON")}
        subprocess.run([sys.executable, "scripts/jsr-release.py", "--help"], cwd=self.directory / "tree",
                       env=environment, check=True, capture_output=True)
        self.assertEqual([path.name for path in (self.directory / "tree/distribution/jsr").iterdir()], ["stage-jsr-package.py"])

    def test_only_the_tag_of_the_pinned_version_passes(self):
        for ref in (f"refs/tags/jsr-v{VERSION}", "refs/heads/rehearsal", "refs/pull/1/merge"):
            self.assertEqual(release.gate(ref), VERSION)
        for ref in (f"refs/tags/v{VERSION}", f"refs/tags/pi-v{VERSION}", "refs/tags/jsr-v999.0.0", f"refs/tags/jsr-v{VERSION}-wrong"):
            with self.subTest(ref=ref), self.assertRaisesRegex(ValueError, "the version the staging script pins"):
                release.gate(ref)

    @staticmethod
    def github(name="jsr", tags="jsr-v*", kind="tag", login="ThibautMelen"):
        environment = {"name": name, "deployment_branch_policy": {"protected_branches": False, "custom_branch_policies": True}, "protection_rules": [{"type": "required_reviewers", "reviewers": [{"type": "User", "reviewer": {"id": 20891897, "login": login}}]}]}
        policies = {"total_count": 1, "branch_policies": [{"name": tags, "type": kind}]}
        return lambda url: json.dumps(policies if url.endswith("deployment-branch-policies") else environment).encode()

    def test_only_the_canonical_tag_requests_publication(self):
        tag = f"refs/tags/jsr-v{VERSION}"
        context = {"GITHUB_REPOSITORY": release.npm.REPOSITORY, "GITHUB_REPOSITORY_ID": release.npm.REPOSITORY_ID}
        never = lambda url: self.fail("no environment lookup is due")
        for ref, event, mode in ((tag, "workflow_dispatch", "inspect"), ("refs/heads/rehearsal", "workflow_dispatch", "publish"), ("refs/pull/1/merge", "pull_request", "inspect")):
            self.assertFalse(release.publishing_preflight(ref, event, mode, {}, never))
        for fork in ({}, {**context, "GITHUB_REPOSITORY": "someone/qrcode-barcode-scanner-rust"}, {**context, "GITHUB_REPOSITORY_ID": "1"}):
            with self.subTest(fork=fork), self.assertRaises(ValueError):
                release.publishing_preflight(tag, "push", "inspect", fork, never)
        self.assertTrue(release.publishing_preflight(tag, "push", "inspect", context, self.github()))
        self.assertTrue(release.publishing_preflight(tag, "workflow_dispatch", "publish", context, self.github()))
        for label, get in {"another environment": self.github(name="npm"), "engine tags": self.github(tags="v*"), "a branch": self.github(kind="branch"), "another reviewer": self.github(login="someone")}.items():
            with self.subTest(label), self.assertRaises(ValueError):
                release.publishing_preflight(tag, "push", "inspect", context, get)

    def test_the_files_checked_are_the_files_of_npm_and_of_this_commit(self):
        self.assertEqual(release.inspect(self.folder, self.digest, self.download), self.files)
        with self.assertRaisesRegex(ValueError, "must be a SHA-256"):
            release.inspect(self.folder, "", self.download)
        with self.assertRaisesRegex(ValueError, "differs from the one the stage job checked"):
            release.inspect(self.folder, "a" * 64, self.download)
        # A stage job that recorded a changed file does not make it the published one.
        (self.folder / "auto.js").write_bytes(b"export const other = 1;\n")
        changed = release.digest(release.read(self.folder))
        with self.assertRaisesRegex(ValueError, "not made from the npm package"):
            release.inspect(self.folder, changed, self.download)

    def test_a_stage_holds_regular_files_only(self):
        (self.folder / "link").symlink_to(self.out)
        with self.assertRaisesRegex(ValueError, "not a regular file"):
            release.read(self.folder)
        with self.assertRaisesRegex(ValueError, "is not a stage"):
            release.read(self.directory / "absent")

    def test_missing_present_and_different_versions(self):
        probe = lambda get, **options: release.registry_probe(self.folder, self.out, get=get, **options)
        self.assertEqual(probe(refused), "missing")
        self.assertEqual(json.loads(self.out.read_text())["outcome"], "MISSING")
        self.assertEqual(probe(self.served(signature=None)), "present")
        receipt = json.loads(self.out.read_text())
        self.assertEqual((receipt["outcome"], receipt["uploaded"], receipt["signature"]), ("EXISTING_MATCH_NO_UPLOAD", False, None))
        self.assertEqual(probe(self.served(), uploaded=True), "present")
        receipt = json.loads(self.out.read_text())
        self.assertEqual((receipt["outcome"], receipt["signature"]), ("PUBLISHED_AND_SIGNED", "https://search.sigstore.dev/?logIndex=4579634569"))
        for changes in ({"/NOTICE": {"size": 7, "checksum": "sha256-" + "0" * 64}}, {"/other.js": {"size": 1, "checksum": "sha256-" + "0" * 64}}):
            for uploaded in (False, True):
                with self.subTest(changes=changes, uploaded=uploaded), self.assertRaisesRegex(ValueError, "never replaced"):
                    probe(self.served(**changes), uploaded=uploaded)
        with self.assertRaises(urllib.error.HTTPError):
            probe(lambda url: refused(url, 500))

    def test_an_upload_is_read_until_it_is_public_and_signed(self):
        answers = [refused, self.served(signature=None), self.served()]
        now, said = [0], []
        get = lambda url: answers[min(now[0] // 10, 2)](url)
        wait = lambda seconds: now.__setitem__(0, now[0] + seconds)
        options = {"clock": lambda: now[0], "sleep": wait, "say": said.append}
        self.assertEqual(release.registry_after_upload(self.folder, self.out, get=get, **options), "present")
        self.assertEqual([line.split(";")[0] for line in said], [f"jsr.io does not list {VERSION} yet", f"JSR shows no signature for {VERSION} yet"])
        # A version that stays unsigned fails the job: it cannot be uploaded again.
        for never, reason in ((refused, "does not list"), (self.served(signature=None), "shows no signature")):
            now[0] = 0
            with self.subTest(reason=reason), self.assertRaisesRegex(ValueError, f"{reason}.*5 minutes after the upload"):
                release.registry_after_upload(self.folder, self.out, get=never, **options)
            self.assertEqual(now[0], release.READBACK_SECONDS)

    def test_symbols_counted_as_jsr_counts_them(self):
        row = lambda kind="interface", access="export", doc=True, **define: {"kind": kind, "declarationKind": access, "def": define, **({"jsDoc": {"doc": "x"}} if doc else {})}
        symbols = [
            [row()], [row(doc=False)], [row(access="private", doc=False)], [row(kind="reference", doc=False)],
            # The implementation of an overloaded function is not a symbol; a lone function is.
            [row("function"), row("function", doc=False), row("function", doc=False, hasBody=True)], [row("function", hasBody=True)],
        ]
        report = {"nodes": {"file:///a.d.ts": {"symbols": [{"name": "x", "declarations": rows} for rows in symbols]}, "file:///b.d.ts": {}}}
        self.assertEqual(release.documented(report), (3, 5))

    def test_the_page_opens_with_an_example_that_imports_the_added_name(self):
        example = release.page_example((release.jsr.HERE / "PAGE.md").read_text())
        self.assertIn(f"from '{release.jsr.NAME}/auto';", example)
        with self.assertRaisesRegex(ValueError, "no JavaScript example"):
            release.page_example("# Page\n")

    def test_every_public_file_is_compared_then_the_exact_version_reads_the_sample(self):
        codes = "qr_code:https://qrc-ai.com/76xMa code128:STOCK-4827"
        commands, printed = [], "".join(f"{profile} {codes}\n" for profile in ("fast", "frame", "full"))
        run = lambda command, **options: commands.append(command) or printed
        with patch.object(release.subprocess, "check_output", run), contextlib.redirect_stdout(io.StringIO()):
            release.consume(self.folder, Path("/deno"), self.served())
            self.assertIn("--minimum-dependency-age=0", commands[0])
            self.assertEqual(commands[0][-1], f"jsr:{release.jsr.NAME}@{VERSION}")
            changed = self.served()
            with self.assertRaisesRegex(ValueError, "serves another auto.js"):
                release.consume(self.folder, Path("/deno"), lambda url, limit: b"other" if url.endswith("/auto.js") else changed(url))
            printed = printed.replace("STOCK-4827", "STOCK")
            with self.assertRaisesRegex(ValueError, "the package read"):
                release.consume(self.folder, Path("/deno"), self.served())

    def test_deno_is_the_pinned_archive(self):
        archive = io.BytesIO()
        with zipfile.ZipFile(archive, "w") as opened:
            opened.writestr("deno", "#!/bin/sh\necho deno fixture\n")
        served = lambda url, timeout: io.BytesIO(archive.getvalue())
        with patch.object(release.urllib.request, "urlopen", served), contextlib.redirect_stdout(io.StringIO()) as said:
            with self.assertRaisesRegex(ValueError, "not the pinned one"):
                release.deno(self.directory / "refused")
            self.assertFalse((self.directory / "refused").exists())
            with patch.object(release, "DENO_SHA256", release.npm.sha(archive.getvalue())):
                release.deno(self.directory / "deno")
        self.assertEqual(said.getvalue(), "deno fixture\n")


if __name__ == "__main__":
    unittest.main()
