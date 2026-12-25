"""Compile the resources that a release's Windows program links (release.bzl).

The program has its icon as icon 1, which its windows take (GPUI loads that
one), and a version block with the edition as its product name and the release's
version, 0.N, as 0.N.0.0. The version is the STABLE_BAE_VERSION stamp of the
status file. rc.exe compiles both into one .res file.
"""

import argparse
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def release_minor(status):
    """N of the release's version 0.N, from Bazel's stable status file."""
    for line in status.read_text().splitlines():
        name, _, value = line.partition(" ")
        if name == "STABLE_BAE_VERSION":
            match = re.fullmatch(r"0\.([0-9]+)", value)
            if not match:
                sys.exit(f"the release version {value!r} is not 0.N")
            return int(match[1])
    sys.exit("the build has no release version: build with --stamp and BAE_VERSION set")


def script(edition, icon, minor):
    numbers = f"0,{minor},0,0"
    version = f"0.{minor}.0.0"
    values = {
        "FileDescription": edition,
        "FileVersion": version,
        "ProductName": edition,
        "ProductVersion": version,
    }
    strings = "\n".join(f'      VALUE "{name}", "{value}"' for name, value in values.items())
    # FILEOS is VOS_NT_WINDOWS32 and FILETYPE is VFT_APP. The strings are US
    # English in Unicode (language 0x0409, code page 1200).
    return f"""\
1 ICON "{icon.as_posix()}"

1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
{strings}
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"""


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rc", type=Path, required=True)
    parser.add_argument("--edition", required=True)
    parser.add_argument("--icon", type=Path, required=True)
    parser.add_argument("--status", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    minor = release_minor(args.status)
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder) / "program.rc"
        source.write_text(script(args.edition, args.icon.absolute(), minor), encoding="ascii")
        # rc.exe loads rcdll.dll from beside itself.
        subprocess.run([args.rc.absolute(), "/nologo", "/fo", args.out.absolute(), source], check=True)


if __name__ == "__main__":
    main()
