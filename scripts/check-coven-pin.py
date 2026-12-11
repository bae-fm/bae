#!/usr/bin/env python3
"""Fails when MODULE.bazel takes coven's module at another revision than the one
Cargo.toml pins coven's crates to.

The typed lints, which come with the module, read what coven's crates of the
same revision declare. Run from the repository's top."""

import re
import sys
from pathlib import Path

CRATE = re.compile(r'git = "https://github\.com/bae-fm/coven", rev = "([0-9a-f]+)"')
MODULE = re.compile(r'git_override\(\s*module_name = "coven",\s*commit = "([0-9a-f]+)"')


def main():
    crates = set(CRATE.findall(Path("Cargo.toml").read_text(encoding="utf-8")))
    module = MODULE.findall(Path("MODULE.bazel").read_text(encoding="utf-8"))
    if len(crates) != 1 or len(module) != 1:
        sys.exit(
            f"Cargo.toml names {len(crates)} coven revisions and MODULE.bazel {len(module)}: "
            "each names one"
        )
    if crates != set(module):
        sys.exit(
            f"Cargo.toml pins coven to {crates.pop()} and MODULE.bazel's git_override to "
            f"{module[0]}: move both in one commit"
        )


main()
