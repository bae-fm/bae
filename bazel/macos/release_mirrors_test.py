#!/usr/bin/env python3
"""Fails when baeium's code holds the address of bae's mirrors, or bae's lacks it.

baeium has no mirrors, so no crate below its bridge may compile the service's
address. bae's code must hold it, so that a renamed host fails this check
instead of leaving it looking for a name that no build has.

Usage: release_mirrors_test.py --bae LIBRARY... --baeium LIBRARY...
Each list is the compiled libraries of one edition's bridge and the crates
below it.
"""

import argparse
import mmap
import os
import sys

# The host of the service that the mirrors are (core/bae-app-base/src/opening.rs).
HOST = b"mirror.bae.fm"


def holds_host(path):
    # An empty file cannot be mapped, and holds nothing.
    if os.path.getsize(path) == 0:
        return False
    with open(path, "rb") as library:
        with mmap.mmap(library.fileno(), 0, access=mmap.ACCESS_READ) as code:
            return code.find(HOST) != -1


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bae", nargs="+", required=True)
    parser.add_argument("--baeium", nargs="+", required=True)
    args = parser.parse_args()

    host = HOST.decode()
    failures = [
        f"the baeium release holds {host} in {os.path.basename(path)}"
        for path in args.baeium
        if holds_host(path)
    ]
    if not any(holds_host(path) for path in args.bae):
        failures.append(f"no library of the bae release holds {host}: update HOST")
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
