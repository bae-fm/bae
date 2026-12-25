#!/usr/bin/env python3
"""Tests for scripts/check-bundled-licenses.py and the table it reads."""

import hashlib
from pathlib import Path
import runpy
import struct
import subprocess
import sys
import tempfile
import unittest
import zipfile

SCRIPTS = Path(__file__).absolute().parent.parent
CHECK = SCRIPTS / "check-bundled-licenses.py"
TABLE = runpy.run_path(str(SCRIPTS.parent / "bazel/deps/bundled_libraries.bzl"))
PACKAGING = runpy.run_path(str(SCRIPTS.parent / "bazel/deps/packaging_parts.bzl"))
# What packaging adds to the app of each platform that it adds programs to.
PARTS = {"linux": PACKAGING["APPIMAGE_PARTS"], "windows": PACKAGING["WINDOWS_PARTS"]}
RUNTIME_CHECK = SCRIPTS / "check-appimage-runtime.py"

# The downloads of scripts/libvips/sources that build libvips and are not in
# it.
BUILD_TOOLS = ("meson", "pkgconf", "nasm", "ninja")

# Each kind of finished app: its platform, its name, and the licenses folder's
# path in it.
APPS = [
    ("macos", "bae.zip", "bae.app/Contents/Resources/licenses"),
    ("macos", "bae.app", "Contents/Resources/licenses"),
    ("ios", "bae.app", "licenses"),
    ("android", "bae.apk", "assets/licenses"),
    ("linux", "bae", "licenses"),
    ("windows", "bae", "licenses"),
]


# The notices of the other third-party code, which each app has too.
NOTICES = ["third-party-notices.txt", "rust-standard-library.html"]


def texts(platform):
    """The files of the platform's licenses folder."""
    return [TABLE["OVERVIEW"]] + NOTICES + [
        TABLE["text_name"](library) for library in TABLE["libraries_of"](platform)
    ]


def packaging_notices(platform, without=()):
    """A notices file with an entry for each part that packaging adds to the
    platform's app, but for those named in `without`."""
    return "".join(
        f"\n{part['name']} {part['version']}".rstrip() + f"\nLicence: {part['licence']}\n"
        for part in PARTS[platform] if part["name"] not in without)


class CheckTest(unittest.TestCase):
    def check(self, platform, app, files):
        """Runs the check of `platform` on an app with `files`, each path to its
        content."""
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / app
            if path.suffix in (".apk", ".zip"):
                with zipfile.ZipFile(path, "w") as zipped:
                    for name, content in files.items():
                        zipped.writestr(name, content)
            else:
                for name, content in files.items():
                    (path / name).parent.mkdir(parents=True, exist_ok=True)
                    (path / name).write_text(content)
            return subprocess.run(
                [sys.executable, CHECK, platform, path], capture_output=True, text=True)

    def folder(self, folder, platform):
        files = {f"{folder}/{name}": "text" for name in texts(platform)}
        if platform in PARTS:
            files[f"{folder}/third-party-notices.txt"] = packaging_notices(platform)
        return files

    def test_an_app_without_licenses_fails(self):
        for platform, app, folder in APPS:
            with self.subTest(platform=platform, app=app):
                result = self.check(platform, app, {"program": "code"})
                self.assertEqual(result.returncode, 1)
                self.assertIn(f"lacks {folder.removeprefix('bae.app/')}/{TABLE['OVERVIEW']}",
                              result.stderr)

    def test_an_app_with_its_texts_passes(self):
        for platform, app, folder in APPS:
            with self.subTest(platform=platform, app=app):
                result = self.check(platform, app, self.folder(folder, platform))
                self.assertEqual(result.returncode, 0, result.stderr)

    def test_an_app_without_third_party_notices_fails(self):
        for platform, app, folder in APPS:
            with self.subTest(platform=platform, app=app):
                files = self.folder(folder, platform)
                for name in NOTICES:
                    del files[f"{folder}/{name}"]
                result = self.check(platform, app, files)
                self.assertEqual(result.returncode, 1)
                for name in NOTICES:
                    self.assertIn(name, result.stderr)

    def test_a_missing_text_is_named(self):
        files = self.folder("licenses", "linux")
        missing = texts("linux")[-1]
        del files[f"licenses/{missing}"]
        result = self.check("linux", "bae", files)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stderr.count("lacks"), 1, result.stderr)
        self.assertIn(f"lacks licenses/{missing}", result.stderr)

    def test_an_empty_text_fails(self):
        files = self.folder("licenses", "linux")
        empty = texts("linux")[1]
        files[f"licenses/{empty}"] = ""
        result = self.check("linux", "bae", files)
        self.assertEqual(result.returncode, 1)
        self.assertIn(f"licenses/{empty} is empty", result.stderr)

    def test_an_app_without_a_part_of_its_packaging_in_its_notices_fails(self):
        for platform, parts in PARTS.items():
            for part in parts:
                with self.subTest(platform=platform, part=part["name"]):
                    files = self.folder("licenses", platform)
                    files["licenses/third-party-notices.txt"] = packaging_notices(
                        platform, without=[part["name"]])
                    result = self.check(platform, "bae", files)
                    self.assertEqual(result.returncode, 1)
                    self.assertIn(f"lacks the notice of {part['name']}", result.stderr)
                    self.assertEqual(result.stderr.count("lacks"), 1, result.stderr)

    def test_an_iphone_app_needs_ffmpeg_alone(self):
        self.assertEqual(
            [library["name"] for library in TABLE["libraries_of"]("ios")], ["FFmpeg"])
        files = self.folder("licenses", "ios")
        self.assertEqual(self.check("ios", "bae.app", files).returncode, 0)
        self.assertEqual(self.check("linux", "bae", files).returncode, 1)


def elf(length):
    """A 64-bit ELF file of `length` bytes that ends with its two section
    headers, as the AppImage runtime does."""
    header = bytearray(length)
    struct.pack_into("<Q", header, 40, length - 128)
    struct.pack_into("<HH", header, 58, 64, 2)
    return bytes(header)


class RuntimeCheckTest(unittest.TestCase):
    def check(self, image, cpu="x64"):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bae.AppImage"
            path.write_bytes(image)
            return subprocess.run(
                [sys.executable, RUNTIME_CHECK, path, cpu],
                capture_output=True, text=True)

    def test_an_image_with_another_runtime_fails_and_names_the_rows(self):
        result = self.check(elf(256) + b"files")
        self.assertEqual(result.returncode, 1)
        self.assertIn("packaging_parts.bzl", result.stderr)

    def test_the_pinned_runtime_gives_where_the_files_start(self):
        check = runpy.run_path(str(RUNTIME_CHECK))
        runtime = elf(256)
        pinned = {"x64": hashlib.sha256(runtime).hexdigest()}
        self.assertEqual(check["files_start"](runtime + b"files", "x64", pinned), 256)


class TableTest(unittest.TestCase):
    def test_each_pinned_library_has_a_row(self):
        archives, patches = [], {}
        for wrap in (SCRIPTS / "libvips/deps/subprojects").glob("*.wrap"):
            fields = dict(
                line.split(" = ", 1) for line in wrap.read_text().splitlines() if " = " in line)
            archives.append(fields["source_filename"])
            patches[fields["source_filename"]] = fields.get("patch_filename")
        for line in (SCRIPTS / "libvips/sources").read_text().splitlines():
            if line and not line.startswith("#"):
                name, filename, *_ = line.split(" ")
                if not name.startswith(BUILD_TOOLS):
                    archives.append(filename)
                    patches[filename] = None
        rows = {library.get("archive"): library for library in TABLE["BUNDLED_LIBRARIES"]
                if "inside" not in library or library["inside"] != "libvips"}
        for archive in archives:
            with self.subTest(archive=archive):
                self.assertIn(archive, rows)
                self.assertIn(rows[archive]["version"], archive)
                # The release has each LGPL library's source as bae builds it.
                if "LGPL" in rows[archive]["licence"]:
                    self.assertEqual(rows[archive].get("patch"), patches[archive])

    def test_the_rows_inside_ffmpeg_name_the_pinned_release(self):
        pinned = (SCRIPTS / "bae-ffmpeg-release").read_text().strip()
        inside = [library for library in TABLE["BUNDLED_LIBRARIES"]
                  if library.get("inside") == "FFmpeg"]
        self.assertTrue(inside)
        for library in inside:
            with self.subTest(library=library["name"]):
                self.assertEqual(library["bae_ffmpeg"], pinned)


if __name__ == "__main__":
    unittest.main()
