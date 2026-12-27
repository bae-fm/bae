#!/usr/bin/env python3
"""Refuse a folder of app_folders.py that has no source file."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from app_folders import SUFFIXES
from source_tokens import listed_files


def check(root: Path) -> list[str]:
    names = listed_files(root)
    return [
        f"{folder}: has no {suffix} file; name the folder that has the code in "
        "scripts/app_folders.py"
        for folder, suffix in SUFFIXES.items()
        if not any(name.startswith(folder) and name.endswith(suffix) for name in names)
    ]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).absolute().parent.parent,
        help="repository root",
    )
    violations = check(parser.parse_args().root)
    for violation in violations:
        print(violation)
    return 1 if violations else 0


if __name__ == "__main__":
    raise SystemExit(main())
