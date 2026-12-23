#!/usr/bin/env python3
"""Trim Bazel's disk cache to what the next run of a job can use.

    trim.py <disk cache> <marker> <budget in MB>

Bazel sets the time of each cache entry that it writes or reads, so an entry
older than the marker file, which setup-bazel writes before the first command,
served nothing in this run. The script removes those entries. When the rest
exceeds the budget, it also removes the largest files until the rest fits: a
missing output makes Bazel run that one action again.
"""

import sys
from pathlib import Path


def main():
    cache, marker, budget = Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3]) * 1_000_000
    started = marker.stat().st_mtime
    used, unused = [], 0
    for path in cache.rglob("*"):
        if not path.is_file():
            continue
        found = path.stat()
        if found.st_mtime < started:
            path.unlink()
            unused += found.st_size
        else:
            used.append((found.st_size, path))
    total = sum(size for size, _ in used)
    print(f"This run used {len(used)} entries, {total / 1e6:.0f} MB, and left {unused / 1e6:.0f} MB unused.")
    removed = 0
    for size, path in sorted(used, reverse=True):
        if total <= budget:
            break
        path.unlink()
        total -= size
        removed += 1
    if removed:
        print(f"Removed the {removed} largest entries to fit {budget / 1e6:.0f} MB.")


main()
