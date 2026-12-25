#!/usr/bin/env python3
"""check-bundled-licenses.py PLATFORM APP

Fails unless the finished app of PLATFORM has the licence text of each library
that bundled_libraries.bzl names for the platform, the list of them, and the
notices of the other third-party code, none of them empty. A Linux or Windows
app's notices must also list what packaging adds to its release
(bazel/deps/packaging_parts.bzl). APP is the app's `.app` or folder, or a zip of
it: an `.apk`, or the Mac release's archive.

check-bundled-libraries.py checks what a finished app loads. This check is its
own script because that one is an input of the libvips builds.
"""

import argparse
from pathlib import Path
import re
import runpy
import sys
import zipfile

TABLE = runpy.run_path(
    str(Path(__file__).absolute().parent.parent / "bazel/deps/bundled_libraries.bzl"))

PACKAGING = runpy.run_path(
    str(Path(__file__).absolute().parent.parent / "bazel/deps/packaging_parts.bzl"))

# What packaging adds to the release of each platform that it adds code to.
PARTS = {"linux": PACKAGING["APPIMAGE_PARTS"], "windows": PACKAGING["WINDOWS_PARTS"]}

# The notices of the other third-party code (bazel/deps/third_party_notices.bzl).
NOTICES = ["third-party-notices.txt", "rust-standard-library.html"]

# The licenses folder in each platform's app.
FOLDERS = {
    "android": "assets/licenses",
    "ios": "licenses",
    "linux": "licenses",
    "macos": "Contents/Resources/licenses",
    "windows": "licenses",
}


def sizes(app):
    """The size of each file of the app, by its path in it."""
    if app.is_dir():
        return {
            file.relative_to(app).as_posix(): file.stat().st_size
            for file in app.rglob("*") if file.is_file()
        }
    with zipfile.ZipFile(app) as zipped:
        found = {info.filename: info.file_size for info in zipped.infolist()}
    # The Mac release's archive has the .app as its one top folder.
    return {
        (name.partition("/")[2] if name.partition("/")[0].endswith(".app") else name): size
        for name, size in found.items()
    }


def problems(platform, app):
    found = sizes(app)
    names = [TABLE["OVERVIEW"]] + NOTICES + [
        TABLE["text_name"](library) for library in TABLE["libraries_of"](platform)
    ]
    for name in names:
        path = f"{FOLDERS[platform]}/{name}"
        if path not in found:
            yield f"{app}: lacks {path}"
        elif not found[path]:
            yield f"{app}: {path} is empty"
        elif platform in PARTS and name == "third-party-notices.txt":
            yield from unlisted_parts(platform, app, path)


def unlisted_parts(platform, app, path):
    """The parts that packaging adds to the platform's release whose entry the
    notices at `path` of the app's folder lack."""
    notices = (app / path).read_text(encoding="utf-8")
    for part in PARTS[platform]:
        title = f"{part['name']} {part['version']}".rstrip()
        if not re.search(rf"(?m)^{re.escape(title)}\nLicence: ", notices):
            yield f"{app}: {path} lacks the notice of {part['name']}"


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("platform", choices=sorted(FOLDERS))
    parser.add_argument("app", type=Path)
    args = parser.parse_args()
    found = list(problems(args.platform, args.app))
    for problem in found:
        print(problem, file=sys.stderr)
    if found:
        return 1
    print(f"{args.app} has its licence texts and third-party notices")
    return 0


if __name__ == "__main__":
    sys.exit(main())
