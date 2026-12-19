#!/usr/bin/env python3
"""Report Xcode's test cases to Bazel before the Apple test runner exits."""

import json
import os
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def descendants(nodes):
    for node in nodes:
        yield node
        yield from descendants(node.get("children", []))


def read_cases(bundle):
    if not bundle.is_dir():
        raise ValueError("Xcode did not write a result bundle")
    result = subprocess.run(
        ["xcrun", "xcresulttool", "get", "test-results", "tests", "--path", str(bundle)],
        check=True,
        stdout=subprocess.PIPE,
    )
    nodes = json.loads(result.stdout)["testNodes"]
    return [node for node in descendants(nodes) if node["nodeType"] == "Test Case"]


def failure_message(node):
    location = node.get("sourceLocation", {})
    if "filePath" in location and "lineNumber" in location:
        return f'{location["filePath"]}:{location["lineNumber"]}: {node["name"]}'
    return node["name"]


def report_case(suite, case):
    name = case["nodeIdentifier"]
    element = ET.SubElement(suite, "testcase", name=name, classname=name.partition("/")[0])
    if "durationInSeconds" in case:
        element.set("time", str(case["durationInSeconds"]))
    if case["result"] == "Skipped":
        ET.SubElement(element, "skipped")
    elif case["result"] == "Failed":
        messages = [
            failure_message(node)
            for node in descendants(case.get("children", []))
            if node["nodeType"] == "Failure Message"
        ]
        detail = "\n".join(messages) or case["name"]
        ET.SubElement(element, "failure", message=detail).text = detail


def filter_names(cases, filters):
    """Each name of the comma list `filters`, and whether a case ran for it."""
    # Xcode omits the module from its identifiers. XCTest also accepts a
    # method name without the trailing () in the filter.
    ran = set()
    for case in cases:
        if case["result"] != "Skipped":
            name = case["nodeIdentifier"]
            ran.add(name.removesuffix("()"))
            ran.add(name.partition("/")[0])
    for requested in filters.split(","):
        if requested and not requested.startswith("-"):
            name = re.sub(r"^\w+\.", "", requested)
            yield requested, name.removesuffix("()") in ran


def report_error(suite, name, message):
    print(message, file=sys.stderr)
    element = ET.SubElement(suite, "testcase", name=name)
    ET.SubElement(element, "error", message=message)


# What rules_apple's macOS runner prints when the filter selected no case of
# the bundle, before it exits with 1.
EMPTY_SELECTION = "error: no tests were executed"


def report_filter_names(suite, cases, run_filter):
    """Record each name of the run's filter, which Bazel gives to each target of
    the run, as a property of the suite. A target cannot tell another target's
    name from a misspelled one, so builds judges the names across the run's
    targets (`unmatched_test_filter`, `matched_test_filter`)."""
    properties = ET.SubElement(suite, "properties")
    for name, ran in filter_names(cases, run_filter):
        kind = "matched_test_filter" if ran else "unmatched_test_filter"
        ET.SubElement(properties, "property", name=kind, value=name)
        if not ran:
            print(f"Xcode ran no test for the filter {name}", file=sys.stderr)


def report(target, status, bundle, run_filter, target_filter, log, stopped=False):
    """The test.xml of a run. `run_filter` is the filter of the Bazel run
    (`--test_filter`), whose names another target of the run may have run;
    `target_filter` is the target's own."""
    root = ET.Element("testsuites")
    suite = ET.SubElement(root, "testsuite", name=target)
    try:
        cases = read_cases(bundle)
        for case in cases:
            report_case(suite, case)
        # rules_apple's runner exits 1 when the filter selected no case of this
        # bundle, which is no fault of a target that another target's name fits.
        empty_selection = (
            status == 1 and not cases and not stopped and run_filter != "" and EMPTY_SELECTION in log
        )
        if empty_selection:
            status = 0
        # Xcode may stop at the first failure. Report a missing selection
        # when the run completed or the runner rejected an empty selection.
        complete = not stopped and (not status or not cases)
        if complete:
            for name, ran in filter_names(cases, target_filter):
                if not ran:
                    report_error(suite, name, f"Xcode ran no test for the filter {name}")
        if complete:
            report_filter_names(suite, cases, run_filter)
        if stopped:
            # The cases Xcode never reached are in no list here.
            report_error(suite, "runner", "The run reached its time limit, and its executor stopped Xcode")
        elif status and suite.find("testcase/failure") is None and suite.find("testcase/error") is None:
            report_error(suite, "runner", f"The test runner exited with code {status}")
        elif not cases and not empty_selection and suite.find("testcase/error") is None:
            report_error(suite, "runner", "Xcode ran no tests")
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError, TypeError, AttributeError) as error:
        report_error(suite, "runner", f"The test runner exited with code {status}. The reporter could not read the results. {error}")

    suite.set("tests", str(len(suite.findall("testcase"))))
    for tag, count in [("failure", "failures"), ("error", "errors"), ("skipped", "skipped")]:
        suite.set(count, str(len(suite.findall(f"testcase/{tag}"))))
    ET.SubElement(suite, "system-out").text = log
    failed = suite.find("testcase/failure") is not None or suite.find("testcase/error") is not None
    return root, status or int(failed)


def main():
    root, status = report(
        os.environ["TEST_TARGET"],
        int(os.environ["TEST_EXIT_CODE"]),
        Path(os.environ["TEST_XCRESULT_BUNDLE_PATH"]),
        os.environ.get("TESTBRIDGE_TEST_ONLY", ""),
        os.environ.get("TEST_TARGET_FILTER", ""),
        Path(os.environ["TEST_LOG_FILE"]).read_text(encoding="utf-8", errors="replace"),
        stopped=os.environ.get("TEST_STOPPED") == "1",
    )
    # Xcode logs and assertion messages can contain characters XML 1.0 forbids.
    xml = re.sub(
        r"[\x00-\x08\x0b\x0c\x0e-\x1f\ud800-\udfff\ufffe\uffff]",
        "\ufffd",
        ET.tostring(root, encoding="unicode"),
    )
    output = Path(os.environ["XML_OUTPUT_FILE"])
    pending = output.with_suffix(".pending")
    pending.write_text(xml, encoding="utf-8")
    pending.replace(output)
    return status


if __name__ == "__main__":
    sys.exit(main())
