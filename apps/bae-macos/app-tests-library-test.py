"""Two hosted launches can read their own library at the same time."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


def write_fixture(directory):
    subprocess.run(
        [sys.executable, Path(__file__).with_name("app-tests-library.py")],
        env=dict(os.environ, TEST_TMPDIR=str(directory)),
        check=True,
    )


class HostedLibraries(unittest.TestCase):
    def test_second_launch_preserves_the_first_library(self):
        with tempfile.TemporaryDirectory() as first, tempfile.TemporaryDirectory() as second:
            write_fixture(first)
            first = Path(first)
            log = first / "app.log"
            log.write_text("smoke")
            write_fixture(second)
            second = Path(second)
            self.assertEqual(log.read_text(), "smoke")
            self.assertTrue((second / "home").is_dir())
            self.assertFalse((second / "app.log").exists())
            for directory in [first, second]:
                fixture = json.loads((directory / "library.json").read_text())
                self.assertEqual(len(fixture["albums"]), 6)
                self.assertEqual(len(list(directory.glob("cover-*.png"))), 6)
                self.assertEqual(fixture["track_seconds"], 30)
                self.assertEqual(fixture["watched_folders"], [])
                for album in fixture["albums"]:
                    cover = Path(album["cover"])
                    self.assertEqual(cover.parent, directory)
                    self.assertTrue(cover.is_file())


if __name__ == "__main__":
    unittest.main()
