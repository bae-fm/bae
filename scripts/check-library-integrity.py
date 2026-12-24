#!/usr/bin/env python3
"""Run SQLite's integrity check of a new library's store.db, and fail on any finding.

bae's schema names SQL functions and collations that only bae registers, so the
check puts stand-ins in their places. It skips CHECK constraints, and a stand-in
computes nothing, which suits a new library alone: its tables that compute a
column or an index through bae's functions and collations are empty.

Usage: check-library-integrity.py STORE_DB
"""

import re
import sqlite3
import sys

MISSING = re.compile(r"(no such function|unknown function|no such collation sequence): (\w+)")


def check(path):
    """The findings of the integrity check, none for a sound database."""
    database = sqlite3.connect(path)
    database.execute("PRAGMA ignore_check_constraints = ON")
    stood_in = set()
    while True:
        try:
            rows = database.execute("PRAGMA integrity_check").fetchall()
            return [row for (row,) in rows if row != "ok"]
        except sqlite3.DatabaseError as error:
            missing = MISSING.search(str(error))
            if not missing or missing[2] in stood_in:
                raise
            stood_in.add(missing[2])
            if "collation" in missing[1]:
                database.create_collation(missing[2], lambda a, b: (a > b) - (a < b))
            else:
                database.create_function(missing[2], -1, lambda *arguments: None, deterministic=True)


def main():
    findings = check(sys.argv[1])
    for finding in findings:
        print(finding, file=sys.stderr)
    sys.exit(1 if findings else 0)


if __name__ == "__main__":
    main()
