#!/usr/bin/env python3
"""Require GPUI views to take a chevron from the reading direction."""

from __future__ import annotations

import argparse
from pathlib import Path

from source_tokens import listed_files

APP = "apps/bae-gpui/"
# One picks a chevron by the reading direction, the other lists the app's pictures.
NAMERS = ("bae-kit/src/text_direction.rs", "bae-kit/src/assets.rs")
CHEVRONS = ('"chevron_left.svg"', '"chevron_right.svg"')


def checked(name: str) -> bool:
    """Whether the file is the app's Rust, which may not name a fixed chevron."""
    return (
        name.endswith(".rs")
        and not name.endswith("_tests.rs")
        and "/tests/" not in name
        and name.removeprefix(APP) not in NAMERS
    )


def problems(source: str) -> list[int]:
    """The lines that name a left or right chevron."""
    return [
        number
        for number, line in enumerate(source.splitlines(), 1)
        if any(chevron in line for chevron in CHEVRONS)
    ]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).absolute().parent.parent)
    args = parser.parse_args()
    failed = False
    for name in listed_files(args.root, APP):
        if not checked(name):
            continue
        for line in problems((args.root / name).read_text()):
            failed = True
            print(
                f"{name}:{line}: Take a chevron from TextDirection::forward_symbol "
                "or TextDirection::back_symbol"
            )
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
