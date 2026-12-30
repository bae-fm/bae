#!/usr/bin/env python3
"""Trim Bazel's disk cache to what this run used.

    trim.py <disk cache> <marker>

Bazel sets the time of each cache entry that it writes or reads, so an entry
older than the marker file, which setup-bazel writes before the first command,
served nothing in this run. The script removes those entries.
"""

import sys
from pathlib import Path


def main():
    cache, marker = Path(sys.argv[1]), Path(sys.argv[2])
    started = marker.stat().st_mtime
    entries, used, unused = 0, 0, 0
    for path in cache.rglob("*"):
        if not path.is_file():
            continue
        found = path.stat()
        if found.st_mtime < started:
            path.unlink()
            unused += found.st_size
        else:
            entries += 1
            used += found.st_size
    print(f"This run used {entries} entries, {used / 1e6:.0f} MB, and left {unused / 1e6:.0f} MB unused.")


main()
