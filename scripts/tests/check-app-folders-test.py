#!/usr/bin/env python3
"""Exercise the app-folders check against planted trees."""

from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).absolute().parents[2]
MODULE_PATH = ROOT / "scripts" / "check-app-folders.py"
sys.path.insert(0, str(MODULE_PATH.parent))
SPEC = importlib.util.spec_from_file_location("check_app_folders", MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"cannot load {MODULE_PATH}")
CHECK = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CHECK
SPEC.loader.exec_module(CHECK)

IOS = "apps/bae-ios/bae/Modules/"


class AppFolderTests(unittest.TestCase):
    def violations(self, planted: dict[str, str]) -> list[str]:
        """The check over a tree with one file in each folder, named by
        `planted` or, for a folder it leaves out, a source file of the folder's
        suffix. A folder whose planted name is empty has no file."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            for folder, suffix in CHECK.SUFFIXES.items():
                name = planted.get(folder, f"Fixture{suffix}")
                if name:
                    path = root / folder / name
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text("")
            return CHECK.check(root)

    def test_a_source_file_in_every_folder_passes(self) -> None:
        self.assertEqual(self.violations({}), [])

    def test_a_folder_with_no_source_file_fails(self) -> None:
        # The iPhone modules and their tests are both under apps/bae-ios, so
        # that folder keeps a source file.
        self.assertEqual(
            self.violations({IOS: "Assets.xcassets/Contents.json"}),
            [
                f"{IOS}: has no .swift file; name the folder that has the code "
                "in scripts/app_folders.py"
            ],
        )

    def test_a_missing_folder_fails(self) -> None:
        self.assertEqual(
            self.violations({IOS: ""}),
            [
                f"{IOS}: has no .swift file; name the folder that has the code "
                "in scripts/app_folders.py"
            ],
        )


if __name__ == "__main__":
    unittest.main()
