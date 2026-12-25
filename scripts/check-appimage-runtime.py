#!/usr/bin/env python3
"""check-appimage-runtime.py IMAGE CPU VPK_VERSION

Prints the byte of the AppImage IMAGE at which its files start, where its
runtime ends. Fails unless the vpk that packed the image, VPK_VERSION, and the
runtime are the ones that the notices are for (bazel/deps/appimage_parts.bzl).
CPU is x64 or arm64.
"""

import argparse
import hashlib
from pathlib import Path
import runpy
import struct
import sys

TABLE = runpy.run_path(
    str(Path(__file__).absolute().parent.parent / "bazel/deps/appimage_parts.bzl"))

READ_AGAIN = ("read vpk's two programs again and correct bazel/deps/appimage_parts.bzl "
              "and bazel/deps/velopack_crates.txt")


def files_start(image, cpu, checksums):
    """Where the runtime, an ELF file, ends: after its section headers."""
    size, count = struct.unpack_from("<HH", image, 58)
    start = struct.unpack_from("<Q", image, 40)[0] + size * count
    checksum = hashlib.sha256(image[:start]).hexdigest()
    if checksum != checksums[cpu]:
        sys.exit(f"the {cpu} runtime has the SHA-256 {checksum}, and the notices are for "
                 f"{checksums[cpu]}: {READ_AGAIN}")
    return start


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("image", type=Path)
    parser.add_argument("cpu", choices=sorted(TABLE["APPIMAGE_RUNTIME_SHA256"]))
    parser.add_argument("vpk_version")
    args = parser.parse_args()
    if args.vpk_version != TABLE["VPK_VERSION"]:
        sys.exit(f"vpk {args.vpk_version} packed the image, and the notices are for vpk "
                 f"{TABLE['VPK_VERSION']}: {READ_AGAIN}")
    print(files_start(args.image.read_bytes(), args.cpu, TABLE["APPIMAGE_RUNTIME_SHA256"]))


if __name__ == "__main__":
    main()
