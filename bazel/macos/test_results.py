#!/usr/bin/env python3
"""Decides whether a Mac test bundle's run under `bazel test` passed.

The macOS test runners run this after xcodebuild (their post_action), with the
run's exit status in TEST_EXIT_CODE, its result bundle in
TEST_XCRESULT_BUNDLE_PATH, Bazel's --test_filter in TESTBRIDGE_TEST_ONLY and
the filter of the test target itself, such as a group's classes, in
TEST_TARGET_FILTER. The run fails when a test failed (xcodebuild's status), or
when a name of either filter ran no test: xcodebuild passes a filter that
matches nothing, such as a file name in place of a type's.

Usage: test_results.py
"""

import json
import os
import re
import subprocess
import sys


def test_cases(tree):
    """The identifiers (`Type/test()`) of the test cases of the result
    bundle's test tree that ran."""
    for node in tree:
        if node.get("nodeType") == "Test Case" and node.get("result") != "Skipped":
            yield node.get("nodeIdentifier", "")
        yield from test_cases(node.get("children", []))


def main():
    status = int(os.environ.get("TEST_EXIT_CODE", "1"))
    both = os.environ.get("TESTBRIDGE_TEST_ONLY", "") + "," + os.environ.get("TEST_TARGET_FILTER", "")
    filters = [f for f in both.split(",") if f and not f.startswith("-")]
    if status or not filters:
        return status
    bundle = os.environ["TEST_XCRESULT_BUNDLE_PATH"]
    tests = json.loads(
        subprocess.run(
            ["xcrun", "xcresulttool", "get", "test-results", "tests", "--path", bundle],
            check=True,
            capture_output=True,
            text=True,
        ).stdout
    )
    ran = list(test_cases(tests.get("testNodes", [])))
    # A filter's name may give the module (`Module.Type`), which the result
    # bundle's identifiers leave out.
    names = {f: re.sub(r"^\w+\.", "", f) for f in filters}
    missed = [f for f, name in names.items() if not any(t == name or t.startswith(name + "/") for t in ran)]
    for name in missed:
        print(f"test_results: the filter {name} ran no test: name a test type, Module.Type or Type/test()", file=sys.stderr)
    return 1 if missed else 0


if __name__ == "__main__":
    sys.exit(main())
