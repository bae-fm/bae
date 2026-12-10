#!/usr/bin/env python3
"""Refuse a Rust file in a workspace crate that none of its targets compiles.

A file no `mod` declaration, `#[path]` or `include!` reaches is never built,
so its tests never run and its code never fails a check: a test file whose
declaration a rename dropped went unnoticed. Every tracked `.rs` file under a
workspace crate's directory must be one `rust_modules` reaches from Cargo's
targets.

With --crate and the crate's targets, as each crate's Bazel check runs it, it
reads that crate alone; with none, every workspace crate from cargo.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

from rust_modules import listed_targets, normalized, reached_files, workspace_targets
from source_tokens import listed_files


def crate_directories(root: Path) -> list[Path]:
    """The directory of each workspace crate."""
    metadata = json.loads(
        subprocess.run(
            [os.environ.get("CARGO", "cargo"), "metadata", "--no-deps", "--format-version", "1"],
            cwd=root,
            check=True,
            capture_output=True,
        ).stdout
    )
    return [normalized(Path(package["manifest_path"]).parent) for package in metadata["packages"]]


def check(root: Path, crates: list[Path], targets: list[tuple[Path, bool]]) -> list[str]:
    """Each Rust file of the tree in one of `crates` that no target of
    `targets` reaches."""
    root = normalized(root)
    reached = reached_files(targets)
    return sorted(
        name
        for name in listed_files(root, "*.rs")
        if normalized(root / name) not in reached
        and any(normalized(root / name).is_relative_to(crate) for crate in crates)
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).absolute().parent.parent,
        help="repository root",
    )
    parser.add_argument(
        "--crate",
        help="the one crate to check, by its folder; every workspace crate, from cargo, when none",
    )
    parser.add_argument("--target", action="append", default=[], help="a target's root file that ships")
    parser.add_argument(
        "--test-target", action="append", default=[], help="a test, bench or example target's root file"
    )
    args = parser.parse_args()
    root = normalized(args.root)
    if args.crate:
        crates = [root / args.crate]
        targets = listed_targets(root, args.target, args.test_target)
    else:
        crates = crate_directories(root)
        targets = workspace_targets(root)
    violations = check(root, crates, targets)
    for violation in violations:
        print(f"{violation}: no target compiles it")
    if violations:
        print(
            "Declare the file's module where it belongs, or delete the file.",
            file=sys.stderr,
        )
    return 1 if violations else 0


if __name__ == "__main__":
    raise SystemExit(main())
