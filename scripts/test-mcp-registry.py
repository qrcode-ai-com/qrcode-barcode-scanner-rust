#!/usr/bin/env python3
"""The MCP Registry listing names the MCP Bundle only when the bundle holds the published npm package. No network."""

import hashlib
import importlib.util
import io
import json
import tarfile
import unittest
import zipfile
from pathlib import Path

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


if __name__ == "__main__":
    unittest.main()
