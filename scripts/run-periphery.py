#!/usr/bin/env python3
"""Runs Periphery over the index stores of a Swift compile, with the Swift files
of each target that the compile built.

    run-periphery.py <periphery> --config <yml> --index-stores <folder>...
        --target NAME=<folder>[,<folder>...]...

Periphery learns which target each file belongs to from a project, which a
Bazel build has none of, so this lists the files of each target's folders in
the file that Periphery's `--file-targets-path` reads. Folders are relative to
the working folder. Periphery fails on a finding (`--strict`).
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path


def file_targets(targets: list[str]) -> dict[str, list[str]]:
    """Each Swift file under the folders of each `NAME=folder,folder` and the
    target names it belongs to."""
    found: dict[str, list[str]] = {}
    for target in targets:
        name, _, folders = target.partition("=")
        if not folders:
            raise SystemExit(f"{target}: it is not NAME=folder[,folder...].")
        for folder in folders.split(","):
            files = sorted(Path(folder).rglob("*.swift"))
            if not files:
                raise SystemExit(f"{folder}: it holds no Swift file.")
            for file in files:
                found.setdefault(str(file), []).append(name)
    return found


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("periphery")
    parser.add_argument("--config", required=True)
    parser.add_argument("--index-stores", nargs="+", required=True)
    parser.add_argument("--target", action="append", default=[], required=True)
    arguments = parser.parse_args()

    with tempfile.TemporaryDirectory() as scratch:
        mapping = Path(scratch) / "file-targets.json"
        mapping.write_text(json.dumps({"fileTargets": file_targets(arguments.target)}))
        command = [
            arguments.periphery, "scan", "--strict", "--skip-build",
            "--config", arguments.config,
            "--file-targets-path", str(mapping),
        ]
        for store in arguments.index_stores:
            command += ["--index-store-path", store]
        sys.exit(subprocess.run(command).returncode)


if __name__ == "__main__":
    main()
