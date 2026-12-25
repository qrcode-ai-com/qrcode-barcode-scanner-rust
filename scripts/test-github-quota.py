#!/usr/bin/env python3
"""A publishing check that GitHub refuses for want of quota says what to do, in every program that reads
GitHub without a token. No network."""

import importlib.util
import unittest
import urllib.error
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

PROGRAMS = ("mcp-release.py", "dotnet-release.py", "ruby-gem.py", "mcp-registry-publish.py")
ENVIRONMENT = "https://api.github.com/repos/o/r/environments/e"


def load(filename):
    spec = importlib.util.spec_from_file_location(filename[:-3].replace("-", "_"), Path(__file__).with_name(filename))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def refusing(module, status, headers):
    """GitHub answering STATUS with HEADERS to every request of MODULE."""
    def refuse(request, **_):
        raise urllib.error.HTTPError(request.full_url, status, "refused", headers, None)

    owner = module if hasattr(module, "build_opener") else module.urllib.request
    return patch.object(owner, "build_opener", lambda *_: SimpleNamespace(open=refuse))


def refusal(module):
    """The error with which MODULE says why it stops."""
    return getattr(module, "Refused", ValueError)


class Quota(unittest.TestCase):
    def test_spent_quota_says_to_rerun(self):
        for program in PROGRAMS:
            module = load(program)
            for status in (403, 429):
                with self.subTest(program=program, status=status), \
                        refusing(module, status, {"x-ratelimit-remaining": "0"}), \
                        self.assertRaisesRegex(refusal(module), "GitHub quota of this machine is spent: rerun"):
                    module.fetch(ENVIRONMENT)

    def test_another_refusal_keeps_its_own_words(self):
        for program in PROGRAMS:
            module = load(program)
            for status, headers in ((403, {"x-ratelimit-remaining": "12"}), (404, {}), (503, {})):
                with self.subTest(program=program, status=status), refusing(module, status, headers), \
                        self.assertRaises(urllib.error.HTTPError) as refused:
                    module.fetch(ENVIRONMENT)
                self.assertEqual(refused.exception.code, status)

    def test_spent_quota_is_never_a_missing_environment(self):
        # ruby-gem.py reads a 404 as "no environment yet, inspect only": a spent quota must stop it instead.
        ruby = load("ruby-gem.py")
        with refusing(ruby, 403, {"x-ratelimit-remaining": "0"}), self.assertRaisesRegex(ruby.Refused, "rerun"):
            ruby.environment()
        with refusing(ruby, 404, {}):
            self.assertIs(ruby.environment(), False)

    def test_every_program_that_reads_github_without_a_token_is_listed(self):
        sources = {path.name: path.read_text() for path in Path(__file__).parent.glob("*.py")
                   if not path.name.startswith("test-")}
        self.assertEqual({name for name, text in sources.items()
                          if 'f"https://api.github.com/repos/{REPOSITORY}' in text and "build_opener" in text},
                         set(PROGRAMS))


if __name__ == "__main__":
    unittest.main()
