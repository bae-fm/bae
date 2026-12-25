#!/usr/bin/env python3
"""Tests for scripts/check-windows-program.py on synthesized programs."""

import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECK = Path(__file__).absolute().parent.parent / "check-windows-program.py"

RT_GROUP_ICON, RT_VERSION, RT_MANIFEST = 14, 16, 24
SECTION_ADDRESS = 0x1000

MANIFEST = b"""<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
  </windowsSettings></application>
</assembly>"""


def aligned(data):
    return data + b"\0" * (-len(data) % 4)


def node(key, value=b"", children=(), text=False):
    body = aligned(b"\0" * 6 + key.encode("utf-16-le") + b"\0\0") + value
    for child in children:
        body = aligned(body) + child
    value_length = len(value) // 2 if text else len(value)
    return struct.pack("<3H", len(body), value_length, int(text)) + body[6:]


def version_block(version, product):
    major, minor = (int(part) for part in version.split("."))
    fixed = struct.pack("<13I", 0xFEEF04BD, 0x10000, major << 16 | minor, 0, *[0] * 9)
    strings = [
        node(name, (value + "\0").encode("utf-16-le"), text=True)
        for name, value in [("FileDescription", product), ("ProductName", product)]
    ]
    return node("VS_VERSION_INFO", fixed, [
        node("StringFileInfo", children=[node("040904b0", children=strings, text=True)], text=True),
    ])


def resource_section(entries):
    """A resource section of `entries`, a list of (type, name, bytes), in one
    language."""
    tree = {}
    for kind, name, body in entries:
        tree.setdefault(kind, {}).setdefault(name, []).append(body)

    def table(count):
        return 16 + 8 * count

    types = sorted(tree)
    names = [(kind, name) for kind in types for name in sorted(tree[kind])]
    leaves = [(kind, name, body) for kind, name in names for body in tree[kind][name]]
    type_at, at = {}, table(len(types))
    for kind in types:
        type_at[kind] = at
        at += table(len(tree[kind]))
    name_at = {}
    for kind, name in names:
        name_at[kind, name] = at
        at += table(len(tree[kind][name]))
    data_entry_at = at
    at += 16 * len(leaves)

    def header(count):
        return struct.pack("<2I4H", 0, 0, 0, 0, 0, count)

    out = header(len(types))
    for kind in types:
        out += struct.pack("<2I", kind, 0x80000000 | type_at[kind])
    for kind in types:
        out += header(len(tree[kind]))
        for name in sorted(tree[kind]):
            out += struct.pack("<2I", name, 0x80000000 | name_at[kind, name])
    index = 0
    for kind, name in names:
        out += header(len(tree[kind][name]))
        for language in range(len(tree[kind][name])):
            out += struct.pack("<2I", 1033 + language, data_entry_at + 16 * index)
            index += 1
    bodies = b""
    for _, _, body in leaves:
        out += struct.pack("<4I", SECTION_ADDRESS + at + len(bodies), len(body), 0, 0)
        bodies += aligned(body)
    return out + bodies


def program(entries):
    section = resource_section(entries)
    optional_size = 112 + 16 * 8
    headers = 0x40 + 4 + 20 + optional_size + 40
    directories = [(0, 0)] * 16
    directories[2] = (SECTION_ADDRESS, len(section))
    optional = struct.pack("<H", 0x20B) + b"\0" * 106 + struct.pack("<I", 16)
    optional += b"".join(struct.pack("<2I", *directory) for directory in directories)
    dos = b"MZ" + b"\0" * 58 + struct.pack("<I", 0x40)
    coff = struct.pack("<2H3I2H", 0x8664, 1, 0, 0, 0, optional_size, 0x22)
    section_header = b".rsrc\0\0\0" + struct.pack(
        "<4I", len(section), SECTION_ADDRESS, len(section), headers) + b"\0" * 16
    return dos + b"PE\0\0" + coff + optional + section_header + section


def complete(version="0.7", product="bae", manifest=MANIFEST):
    return [
        (RT_GROUP_ICON, 1, b"icon"),
        (RT_VERSION, 1, version_block(version, product)),
        (RT_MANIFEST, 1, manifest),
    ]


class WindowsProgramTests(unittest.TestCase):
    def check(self, entries):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "bae.exe"
            path.write_bytes(program(entries))
            return subprocess.run(
                [sys.executable, CHECK, path, "--edition", "bae", "--version", "0.7"],
                capture_output=True, text=True,
            )

    def assert_refused(self, entries, problem):
        result = self.check(entries)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(problem, result.stderr)

    def test_accepts_a_program_with_its_manifest_icon_and_version(self):
        result = self.check(complete())
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_refuses_a_program_without_icon_1(self):
        self.assert_refused(complete()[1:], "no icon 1")

    def test_refuses_a_program_without_a_version_block(self):
        entries = [entry for entry in complete() if entry[0] != RT_VERSION]
        self.assert_refused(entries, "no version block")

    def test_refuses_another_version(self):
        self.assert_refused(complete(version="0.6"), "version is 0.6.0.0, not 0.7.0.0")

    def test_refuses_another_product_name(self):
        self.assert_refused(complete(product="baeium"), "product name is 'baeium', not 'bae'")

    def test_refuses_a_manifest_without_per_monitor_dpi(self):
        manifest = MANIFEST.replace(b"PerMonitorV2", b"system")
        self.assert_refused(complete(manifest=manifest), "per-monitor DPI")

    def test_refuses_a_second_manifest(self):
        self.assert_refused(complete() + [(RT_MANIFEST, 2, MANIFEST)], "2 manifests")


if __name__ == "__main__":
    unittest.main()
