"""Lay out the folder of the GPUI app on Linux as the AppDir that an AppImage packs (release.bzl).

usr/ has the release's folder. AppRun is what an AppImage starts, and the desktop
entry and the icons at the root are what names and draws the image. Those under
usr/share/ are where a system that installs the image's files looks for them.
"""

import argparse
import os
from pathlib import Path

from stage_release import copy

# `%F` passes the folders that a person opens with bae from a file manager.
DESKTOP_ENTRY = """\
[Desktop Entry]
Type=Application
Name={name}
Exec={name} %F
Icon={app_id}
StartupWMClass={app_id}
MimeType=inode/directory;
Categories=AudioVideo;Audio;Player;
"""


def stage(release, icons, name, app_id, appdir):
    for file in sorted(release.rglob("*")):
        if not file.is_file():
            continue
        path = file.relative_to(release)
        # Bazel makes each file of a folder it built executable.
        mode = 0o644 if path.parts[0] == "licenses" else 0o755
        copy(file, appdir / "usr" / path, mode)

    os.symlink(f"usr/bin/{name}", appdir / "AppRun")

    applications = appdir / "usr" / "share" / "applications"
    applications.mkdir(parents=True)
    for folder in [appdir, applications]:
        (folder / f"{app_id}.desktop").write_text(DESKTOP_ENTRY.format(name=name, app_id=app_id))

    # An icon's file name is its size.
    hicolor = appdir / "usr" / "share" / "icons" / "hicolor"
    for icon in icons:
        size = int(icon.stem)
        copy(icon, hicolor / f"{size}x{size}" / "apps" / f"{app_id}.png", 0o644)
    largest = max(icons, key=lambda icon: int(icon.stem))
    for file_name in [f"{app_id}.png", ".DirIcon"]:
        copy(largest, appdir / file_name, 0o644)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--release", type=Path, required=True)
    parser.add_argument("--icons", type=Path, nargs="+", required=True)
    parser.add_argument("--name", required=True)
    parser.add_argument("--app-id", required=True)
    parser.add_argument("--appdir", type=Path, required=True)
    args = parser.parse_args()
    stage(args.release, args.icons, args.name, args.app_id, args.appdir)


if __name__ == "__main__":
    main()
