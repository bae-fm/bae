#!/usr/bin/env python3
"""Check the resources of a release's Windows program.

Windows reads them from the program, and vpk copies them to the launcher it
makes. The program must have:

- one manifest, which declares per-monitor DPI awareness (GPUI's);
- icon 1, which the program's windows take;
- a version block with the edition as its product name and the release's
  version 0.N as 0.N.0.0.

Usage: check-windows-program.py PROGRAM --edition EDITION --version 0.N
"""

import argparse
import importlib.util
import struct
import sys
import xml.etree.ElementTree
from pathlib import Path

RT_GROUP_ICON = 14
RT_VERSION = 16
RT_MANIFEST = 24
DPI_AWARENESS = "{http://schemas.microsoft.com/SMI/2016/WindowsSettings}dpiAwareness"
# The signature that starts the fixed part of a version block.
FIXED_FILE_INFO = 0xFEEF04BD


def load_pe_reader():
    path = Path(__file__).absolute().parent / "check-bundled-libraries.py"
    spec = importlib.util.spec_from_file_location("check_bundled_libraries", path)
    module = importlib.util.module_from_spec(spec)
    # dataclasses look their module up here.
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def resources(data):
    """Each resource of a PE file, as ((type, name, language), bytes). A type or
    a name is its number, or None for one with a string name."""
    layout = load_pe_reader().pe_layout(data)
    if layout is None:
        sys.exit("the program is not a PE file")
    _, offset_of, directory = layout
    address, _ = directory(2)
    if not address:
        return []
    base = offset_of(address)

    def entries(table, path):
        named, numbered = struct.unpack_from("<2H", data, base + table + 12)
        for index in range(named + numbered):
            key, target = struct.unpack_from("<2I", data, base + table + 16 + 8 * index)
            below = path + (None if key & 0x80000000 else key,)
            if target & 0x80000000:
                yield from entries(target & 0x7FFFFFFF, below)
            else:
                start, size = struct.unpack_from("<2I", data, base + target)
                at = offset_of(start)
                yield below, data[at:at + size]

    return list(entries(0, ()))


def version_node(block, start):
    """The node of a version block at `start`: its key, its value's bytes and
    its children."""
    def aligned(offset):
        return (offset + 3) & ~3

    length, value_length, is_text = struct.unpack_from("<3H", block, start)
    end = start + length
    key_end = start + 6
    while block[key_end:key_end + 2] != b"\0\0":
        key_end += 2
    key = block[start + 6:key_end].decode("utf-16-le")
    value = aligned(key_end + 2)
    # A text value's length counts characters.
    size = value_length * (2 if is_text else 1)
    children = []
    at = aligned(value + size)
    while at < end:
        children.append(version_node(block, at))
        at = aligned(at + struct.unpack_from("<H", block, at)[0])
    return key, block[value:value + size], children


def version_of(block):
    """The file version and the strings of a version block."""
    _, fixed, children = version_node(block, 0)
    signature, _, high, low = struct.unpack_from("<4I", fixed)
    if signature != FIXED_FILE_INFO:
        sys.exit("the program's version block has no fixed part")
    strings = {
        name: value.decode("utf-16-le").rstrip("\0")
        for key, _, tables in children if key == "StringFileInfo"
        for _, _, table in tables
        for name, value, _ in table
    }
    return f"{high >> 16}.{high & 0xFFFF}.{low >> 16}.{low & 0xFFFF}", strings


def problems(data, edition, version):
    found = resources(data)
    missing = []

    manifests = [body for path, body in found if path[0] == RT_MANIFEST]
    if len(manifests) != 1:
        missing.append(f"the program has {len(manifests)} manifests, not one")
    else:
        root = xml.etree.ElementTree.fromstring(manifests[0].decode("utf-8-sig"))
        awareness = root.findtext(f".//{DPI_AWARENESS}", default="")
        if "PerMonitorV2" not in awareness:
            missing.append("the manifest does not declare per-monitor DPI awareness")

    if not any(path[:2] == (RT_GROUP_ICON, 1) for path, _ in found):
        missing.append("the program has no icon 1")

    blocks = [body for path, body in found if path[0] == RT_VERSION]
    if not blocks:
        missing.append("the program has no version block")
    else:
        number, strings = version_of(blocks[0])
        if number != f"{version}.0.0":
            missing.append(f"the program's version is {number}, not {version}.0.0")
        if strings.get("ProductName") != edition:
            missing.append(f"the program's product name is {strings.get('ProductName')!r}, not {edition!r}")
    return missing


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("program", type=Path)
    parser.add_argument("--edition", required=True)
    parser.add_argument("--version", required=True)
    args = parser.parse_args()

    missing = problems(args.program.read_bytes(), args.edition, args.version)
    for problem in missing:
        print(f"{args.program}: {problem}", file=sys.stderr)
    if missing:
        sys.exit(1)
    print(f"{args.program} has its manifest, icon and version {args.version}.0.0")


if __name__ == "__main__":
    main()
