"""Two hosted launches can read their own library at the same time."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


def write_fixture(directory, bundle):
    subprocess.run(
        [sys.executable, Path(__file__).with_name("app-tests-library.py"), bundle],
        env=dict(os.environ, TEST_TMPDIR=str(directory)),
        check=True,
    )


class HostedLibraries(unittest.TestCase):
    def test_second_launch_preserves_the_first_library(self):
        with tempfile.TemporaryDirectory() as first, tempfile.TemporaryDirectory() as second:
            write_fixture(first, "baeAppTests")
            first = Path(first)
            address = first / "home/.bae/host-test-catalog-server"
            server = address.read_text()
            log = first / "app.log"
            log.write_text("import")
            write_fixture(second, "baeAppSmokeTests")
            second = Path(second)
            self.assertEqual(address.read_text(), server)
            self.assertEqual(log.read_text(), "import")
            self.assertTrue((second / "home").is_dir())
            self.assertFalse((second / "app.log").exists())
            for directory, count in [(first, 40), (second, 6)]:
                fixture = json.loads((directory / "library.json").read_text())
                self.assertEqual(len(fixture["albums"]), count)
                self.assertEqual(len(list(directory.glob("cover-*.png"))), count)
                for album in fixture["albums"]:
                    cover = Path(album["cover"])
                    self.assertEqual(cover.parent, directory)
                    self.assertTrue(cover.is_file())


if __name__ == "__main__":
    unittest.main()
