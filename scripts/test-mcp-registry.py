#!/usr/bin/env python3
"""The MCP Registry listing names the MCP Bundle only when mcpb.yml built it at the tag of its version and it holds the
published npm package. No network."""

import hashlib
import importlib.util
import io
import json
import tarfile
import unittest
import zipfile
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("mcp_registry", Path(__file__).with_name("mcp-registry-publish.py"))
registry = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(registry)

FILES = {"package.json": b'{"name": "adapter"}', "server.json": b"{}", "src/server.mjs": b"export {};"}
SERVER = {"name": registry.SERVER, "version": registry.VERSION, "packages": [{"registryType": "npm"}]}


def npm(files=FILES):
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as archive:
        for name, data in files.items():
            member = tarfile.TarInfo("package/" + name)
            member.size = len(data)
            archive.addfile(member, io.BytesIO(data))
    return out.getvalue()


def mcpb(files=FILES, version=registry.VERSION):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as archive:
        archive.writestr("manifest.json", json.dumps({"version": version}))
        archive.writestr("node_modules/other/index.js", b"")
        archive.writestr(f"node_modules/{registry.PACKAGE}/", b"")
        for name, data in files.items():
            archive.writestr(f"node_modules/{registry.PACKAGE}/{name}", data)
    return out.getvalue()


class Bundle(unittest.TestCase):
    def test_the_bundle_of_the_npm_package_becomes_the_second_package(self):
        bundle = mcpb()
        listed = registry.with_bundle(SERVER, bundle, npm())
        self.assertEqual(listed["packages"], [{"registryType": "npm"}, {
            "registryType": "mcpb",
            "identifier": f"https://github.com/{registry.REPOSITORY}/releases/download/mcpb-v{registry.VERSION}/"
                          f"qrcode-barcode-scanner-{registry.VERSION}.mcpb",
            "fileSha256": hashlib.sha256(bundle).hexdigest(),
            "transport": {"type": "stdio"},
        }])
        self.assertEqual(len(SERVER["packages"]), 1, "the source manifest must not change")
        self.assertEqual({key: value for key, value in listed.items() if key != "packages"},
                         {key: value for key, value in SERVER.items() if key != "packages"})

    def test_another_bundle_is_refused(self):
        changed = {**FILES, "src/server.mjs": b"export { other };"}
        missing = {name: data for name, data in FILES.items() if name != "server.json"}
        for name, bundle, words in (
            ("changed file", mcpb(changed), "other files"),
            ("missing file", mcpb(missing), "other files"),
            ("file of its own", mcpb({**FILES, "postinstall.mjs": b""}), "other files"),
            ("another version", mcpb(version="0.0.1"), "another version"),
        ):
            with self.subTest(name), self.assertRaisesRegex(ValueError, words):
                registry.with_bundle(SERVER, bundle, npm())

    def proof(self, attestations, code=0):
        """require_our_build() with ATTESTATIONS from GitHub and a gh that ends with CODE; returns the commands run."""
        ran = []

        def run(command, *, cwd, env, **_):
            ran.append((command, env, (cwd / "bundle.mcpb").read_bytes(), (cwd / "provenance.jsonl").read_text()))
            return SimpleNamespace(returncode=code, stderr="Error: another repository")

        answer = json.dumps({"attestations": attestations}).encode()
        with patch.object(registry, "fetch", lambda url: (200, answer) if url.endswith(
                "/attestations/sha256:" + hashlib.sha256(b"bundle").hexdigest()) else self.fail(url)), \
                patch.object(registry.subprocess, "run", run), \
                patch.dict(registry.os.environ, {"GH_TOKEN": "x", "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "x"}):
            registry.require_our_build(b"bundle")
        return ran

    def test_the_whole_bundle_is_proved_by_its_workflow_and_its_tag(self):
        (command, env, bundle, provenance), = self.proof([{"bundle": {"a": 1}}, {"bundle": None}])
        self.assertEqual((bundle, provenance), (b"bundle", '{"a": 1}\n'))
        self.assertEqual(set(env), {"PATH", "HOME", "GH_CONFIG_DIR"}, "gh receives no token")
        asked = dict(zip(command[4:-1:2], command[5:-1:2]))
        self.assertEqual(asked, {
            "--bundle": "provenance.jsonl", "--repo": registry.REPOSITORY,
            "--signer-workflow": f"{registry.REPOSITORY}/.github/workflows/mcpb.yml",
            "--source-ref": f"refs/tags/mcpb-v{registry.VERSION}",
        })
        self.assertEqual(command[-1], "--deny-self-hosted-runners")

    def test_a_bundle_without_a_valid_proof_is_refused(self):
        with self.assertRaisesRegex(ValueError, "no build provenance"):
            self.proof([])
        with self.assertRaisesRegex(ValueError, "refused: Error: another repository"):
            self.proof([{"bundle": {"a": 1}}], code=1)


if __name__ == "__main__":
    unittest.main()
