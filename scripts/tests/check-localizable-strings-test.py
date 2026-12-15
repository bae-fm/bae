#!/usr/bin/env python3
"""Exercise the localizable strings check: it passes when the compiled strings
and the catalog agree, and fails on each kind of offender."""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECK = Path(__file__).absolute().parents[1] / "check_localizable_strings.py"


def translated(value: str) -> dict:
    return {"stringUnit": {"state": "translated", "value": value}}


class CheckTests(unittest.TestCase):
    def run_check(self, compiled: list[str], catalog: dict, *flags: str) -> subprocess.CompletedProcess:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            data = root / "bae.stringsdata"
            data.mkdir()
            (data / "View.stringsdata").write_text(
                json.dumps({"tables": {"Localizable": [{"key": key} for key in compiled]}})
            )
            (root / "catalog.xcstrings").write_text(json.dumps({"strings": catalog}))
            loc_gen = root / "loc-gen"
            loc_gen.write_text("#!/bin/sh\nprintf 'de\\nfr\\n'\n")
            loc_gen.chmod(0o755)
            return subprocess.run(
                [
                    sys.executable, str(CHECK),
                    "--stringsdata", str(data),
                    "--catalog", str(root / "catalog.xcstrings"),
                    "--loc-gen", str(loc_gen),
                    *flags,
                ],
                capture_output=True,
                text=True,
            )

    @staticmethod
    def entry(*locales: str) -> dict:
        return {"localizations": {locale: translated(locale) for locale in locales}}

    def test_a_catalog_that_agrees_with_the_code_passes(self) -> None:
        done = self.run_check(["Play"], {"Play": self.entry("de", "fr")})
        self.assertEqual(done.returncode, 0, done.stdout)

    def test_a_compiled_string_the_catalog_lacks_fails(self) -> None:
        done = self.run_check(["Play", "Stop"], {"Play": self.entry("de", "fr")})
        self.assertEqual(done.returncode, 1)
        self.assertIn("'Stop'", done.stdout)

    def test_a_catalog_key_no_code_compiles_fails_unless_allowed(self) -> None:
        catalog = {"Play": self.entry("de", "fr"), "Old": self.entry("de", "fr")}
        done = self.run_check(["Play"], catalog)
        self.assertEqual(done.returncode, 1)
        self.assertIn("'Old'", done.stdout)
        allowed = self.run_check(["Play"], catalog, "--allow-unreferenced-catalog-keys")
        self.assertEqual(allowed.returncode, 0, allowed.stdout)

    def test_a_key_missing_a_translation_fails(self) -> None:
        done = self.run_check(["Play"], {"Play": self.entry("de")})
        self.assertEqual(done.returncode, 1)
        self.assertIn("fr", done.stdout)


if __name__ == "__main__":
    unittest.main()
