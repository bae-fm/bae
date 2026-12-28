"""Check that the runs of one build of a Mac test host share one copy of it."""

import fcntl
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

import apple_test_host
from apple_test_host import KEEP_IDLE, build_name, place, prune, scan


def signed_app(folder, resource):
    """An app bundle in `folder`, signed ad hoc, whose resource holds
    `resource`."""
    app = folder / "host.app"
    (app / "Contents/MacOS").mkdir(parents=True)
    (app / "Contents/Resources").mkdir()
    shutil.copy("/usr/bin/true", app / "Contents/MacOS/host")
    (app / "Contents/Resources/resource.txt").write_text(resource)
    (app / "Contents/Info.plist").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<plist version="1.0"><dict>'
        "<key>CFBundleExecutable</key><string>host</string>"
        "<key>CFBundleIdentifier</key><string>fm.bae.testhost</string>"
        "</dict></plist>\n"
    )
    subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", str(app)], check=True, capture_output=True)
    return app


class TestHostPlacement(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(dir=os.environ.get("TEST_TMPDIR"))
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name)
        self.root = self.path / "test-hosts"
        self.root.mkdir()

    def test_the_runs_of_a_build_launch_one_copy(self):
        app = signed_app(self.path / "first", "first")
        folder, held = place(self.root, app)
        held.close()
        self.assertEqual(folder.name, build_name(app))
        binary = folder / "host.app/Contents/MacOS/host"
        again, held = place(self.root, app)
        held.close()
        # macOS keys its scan to the file, so a later run launches the same one.
        self.assertEqual(again, folder)
        self.assertEqual((again / "host.app/Contents/MacOS/host").stat().st_ino, binary.stat().st_ino)
        # A change to any file of the bundle is another build.
        other = signed_app(self.path / "second", "second")
        self.assertNotEqual(build_name(other), folder.name)

    def test_a_build_is_scanned_once_before_another_run_can_start_it(self):
        app = signed_app(self.path / "first", "first")
        build = self.root / build_name(app)
        scanned = []

        def check(copy):
            scanned.append(copy)
            self.assertEqual((copy / "Contents/Resources/resource.txt").read_text(), "first")
            # No run finds the build until its scan ends, and another run's
            # placement waits for the folder's lock.
            self.assertFalse(build.exists())
            with (self.root / ".lock").open("a") as gate, self.assertRaises(BlockingIOError):
                fcntl.flock(gate, fcntl.LOCK_EX | fcntl.LOCK_NB)

        for _ in range(2):
            _, held = place(self.root, app, check)
            held.close()
        self.assertEqual(len(scanned), 1)

    def test_a_build_whose_scan_did_not_end_is_scanned_by_the_next_run(self):
        app = signed_app(self.path / "first", "first")

        def stop(copy):
            raise RuntimeError("The run ended during the scan.")

        with self.assertRaisesRegex(RuntimeError, "ended during the scan"):
            place(self.root, app, stop)
        self.assertFalse((self.root / build_name(app)).exists())
        scanned = []
        folder, held = place(self.root, app, scanned.append)
        held.close()
        self.assertEqual(len(scanned), 1)
        self.assertEqual([entry for entry in self.root.iterdir() if entry.is_dir()], [folder])

    def test_a_scan_that_fails_says_why(self):
        with self.assertRaisesRegex(RuntimeError, "Cannot find file"):
            scan(self.path / "nothing.app")

    def test_a_host_that_seals_no_files_names_no_build(self):
        app = signed_app(self.path / "first", "first")
        # An executable signed on its own, as the linker signs one, seals no
        # other file of its bundle.
        alone = self.path / "host"
        shutil.copy("/usr/bin/true", alone)
        subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", str(alone)], check=True, capture_output=True)
        shutil.move(alone, app / "Contents/MacOS/host")
        with self.assertRaisesRegex(RuntimeError, "seals none of its files"):
            build_name(app)

    def test_a_prune_keeps_the_held_builds_and_the_last_used_idle_ones(self):
        builds = [f"build{number}" for number in range(KEEP_IDLE + 3)]
        for age, name in enumerate(builds):
            (self.root / name).mkdir()
            (self.root / (name + ".lock")).touch()
            os.utime(self.root / name, (1000 - age, 1000 - age))
        (self.root / ".new-left").mkdir()
        # A run holds the oldest build.
        with (self.root / (builds[-1] + ".lock")).open("a") as held:
            fcntl.flock(held, fcntl.LOCK_SH)
            prune(self.root, builds[0])
        kept = builds[: KEEP_IDLE + 1] + [builds[-1]]
        self.assertEqual(sorted(entry.name for entry in self.root.iterdir() if entry.is_dir()), sorted(kept))
        for name in set(builds) - set(kept):
            self.assertFalse((self.root / (name + ".lock")).exists())

    def test_a_run_needs_the_test_host_folder(self):
        environment = {name: value for name, value in os.environ.items() if name != "BUILDS_TEST_HOSTS"}
        done = subprocess.run(
            [sys.executable, apple_test_host.__file__, "host.app", "--", "/usr/bin/true"],
            env=environment,
            capture_output=True,
            text=True,
        )
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("BUILDS_TEST_HOSTS is not set", done.stderr)


if __name__ == "__main__":
    unittest.main()
