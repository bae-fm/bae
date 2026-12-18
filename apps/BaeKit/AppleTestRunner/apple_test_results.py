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


def missed_filters(cases, filters):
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
            if name.removesuffix("()") not in ran:
                yield requested


def report_error(suite, name, message):
    print(message, file=sys.stderr)
    element = ET.SubElement(suite, "testcase", name=name)
    ET.SubElement(element, "error", message=message)


def report(target, status, bundle, filters, log, stopped=False):
    root = ET.Element("testsuites")
    suite = ET.SubElement(root, "testsuite", name=target)
    try:
        cases = read_cases(bundle)
        for case in cases:
            report_case(suite, case)
        # Xcode may stop at the first failure. Report a missing selection
        # when the run completed or the runner rejected an empty selection.
        if not stopped and (not status or not cases):
            for name in missed_filters(cases, filters):
                report_error(suite, name, f"Xcode ran no test for the filter {name}")
        if stopped:
            # The cases Xcode never reached are in no list here.
            report_error(suite, "runner", "The run reached its time limit, and its executor stopped Xcode")
        elif status and suite.find("testcase/failure") is None and suite.find("testcase/error") is None:
            report_error(suite, "runner", f"The test runner exited with code {status}")
        elif len(suite) == 0:
            report_error(suite, "runner", "Xcode ran no tests")
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError, TypeError, AttributeError) as error:
        report_error(suite, "runner", f"The test runner exited with code {status}. The reporter could not read the results. {error}")

    suite.set("tests", str(len(suite)))
    for tag, count in [("failure", "failures"), ("error", "errors"), ("skipped", "skipped")]:
        suite.set(count, str(len(suite.findall(f"testcase/{tag}"))))
    ET.SubElement(suite, "system-out").text = log
    failed = suite.find("testcase/failure") is not None or suite.find("testcase/error") is not None
    return root, status or int(failed)


def main():
    filters = ",".join(os.environ.get(key, "") for key in ("TESTBRIDGE_TEST_ONLY", "TEST_TARGET_FILTER"))
    root, status = report(
        os.environ["TEST_TARGET"],
        int(os.environ["TEST_EXIT_CODE"]),
        Path(os.environ["TEST_XCRESULT_BUNDLE_PATH"]),
        filters,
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
