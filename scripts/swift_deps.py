"""Reads the names a Swift file uses, from the dependency file (`.swiftdeps`)
the compiler writes beside the file's object.

The compiler records each declaration a file looks up by name, by the type it
looks it up in: a use of the member `title` of `BaeBridge.BridgeAlbum` is a
`member` node whose context is that type's mangled name and whose name is
`title`. Xcode's compilation cache keeps these files with each compile it
answers, so a build that compiled nothing has them too.

The file is an LLVM bitstream (signature `DEPS`), as
swift/include/swift/AST/FineGrainedDependencyFormat.h describes.
"""

from __future__ import annotations

import subprocess
from dataclasses import dataclass
from pathlib import Path

SIGNATURE = b"DEPS"

# FineGrainedDependencyFormat.h's record kinds.
SOURCE_FILE_DEP_GRAPH_NODE = 2
IDENTIFIER_NODE = 5

# fine_grained_dependencies::NodeKind.
MEMBER = 3


@dataclass(frozen=True)
class Use:
    """A member the file looks up: `name` in the type mangled as `context`."""

    context: str
    name: str


class _Bits:
    def __init__(self, data: bytes, at: int):
        self.data = data
        self.bit = at * 8

    def done(self) -> bool:
        return self.bit >= len(self.data) * 8

    def fixed(self, width: int) -> int:
        value = 0
        for shift in range(width):
            byte = self.data[self.bit >> 3]
            value |= ((byte >> (self.bit & 7)) & 1) << shift
            self.bit += 1
        return value

    def vbr(self, width: int) -> int:
        value, shift = 0, 0
        high = 1 << (width - 1)
        while True:
            piece = self.fixed(width)
            value |= (piece & (high - 1)) << shift
            shift += width - 1
            if not piece & high:
                return value

    def align(self):
        self.bit = (self.bit + 31) & ~31


_FIXED, _VBR, _ARRAY, _CHAR6, _BLOB = 1, 2, 3, 4, 5


def _records(data: bytes):
    """Each (block id, record code, operands, blob) of the bitstream."""
    bits = _Bits(data, len(SIGNATURE))
    block_info: dict[int, list] = {}
    # (block id, abbreviation width, abbreviations)
    stack = [(-1, 2, [])]
    info_block = None
    while not bits.done():
        block, width, abbrevs = stack[-1]
        if len(data) * 8 - bits.bit < width:
            break
        code = bits.fixed(width)
        if code == 0:  # END_BLOCK
            bits.align()
            stack.pop()
            if not stack:
                break
            continue
        if code == 1:  # ENTER_SUBBLOCK
            new_block = bits.vbr(8)
            new_width = bits.vbr(4)
            bits.align()
            bits.fixed(32)
            stack.append((new_block, new_width, list(block_info.get(new_block, []))))
            continue
        if code == 2:  # DEFINE_ABBREV
            ops = []
            for _ in range(bits.vbr(5)):
                if bits.fixed(1):
                    ops.append(("literal", bits.vbr(8)))
                else:
                    encoding = bits.fixed(3)
                    value = bits.vbr(5) if encoding in (_FIXED, _VBR) else 0
                    ops.append((encoding, value))
            if block == 0:
                block_info.setdefault(info_block, []).append(ops)
            else:
                abbrevs.append(ops)
            continue
        if code == 3:  # UNABBREV_RECORD
            record = bits.vbr(6)
            operands = [bits.vbr(6) for _ in range(bits.vbr(6))]
            blob = None
        else:
            ops = abbrevs[code - 4]
            values, blob = [], None
            at = 0
            while at < len(ops):
                kind, value = ops[at]
                if kind == "literal":
                    values.append(value)
                elif kind == _FIXED:
                    values.append(bits.fixed(value))
                elif kind == _VBR:
                    values.append(bits.vbr(value))
                elif kind == _CHAR6:
                    values.append(bits.fixed(6))
                elif kind == _ARRAY:
                    element_kind, element_value = ops[at + 1]
                    for _ in range(bits.vbr(6)):
                        if element_kind == _FIXED:
                            values.append(bits.fixed(element_value))
                        elif element_kind == _VBR:
                            values.append(bits.vbr(element_value))
                        else:
                            values.append(bits.fixed(6))
                    at += 1
                elif kind == _BLOB:
                    length = bits.vbr(6)
                    bits.align()
                    start = bits.bit >> 3
                    blob = data[start : start + length]
                    bits.bit += length * 8
                    bits.align()
                at += 1
            record, operands = values[0], values[1:]
        if block == 0:
            if record == 1:  # SETBID
                info_block = operands[0]
            continue
        yield block, record, operands, blob


def uses(path: Path) -> set[Use]:
    """The members the file whose dependency file is `path` looks up."""
    data = path.read_bytes()
    if not data.startswith(SIGNATURE):
        raise SystemExit(f"{path}: it is no Swift dependency file.")
    names = [""]
    found = set()
    for _, record, operands, blob in _records(data):
        if record == IDENTIFIER_NODE:
            names.append(blob.decode())
        elif record == SOURCE_FILE_DEP_GRAPH_NODE:
            kind, _aspect, context, name, provides = operands[:5]
            if kind == MEMBER and not provides:
                found.add(Use(names[context], names[name]))
    return found


def demangled(contexts: set[str]) -> dict[str, str]:
    """Each mangled type name of `contexts` and the type it names, such as
    `BaeBridge.BridgeAlbum`."""
    ordered = sorted(contexts)
    shown = subprocess.run(
        ["xcrun", "swift-demangle", "--compact"],
        input="".join(f"$s{context}\n" for context in ordered),
        check=True,
        capture_output=True,
        text=True,
    ).stdout.splitlines()
    if len(shown) != len(ordered):
        raise SystemExit("swift-demangle printed a line count that differs from the names it read.")
    return dict(zip(ordered, shown))
