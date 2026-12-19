"""Check what the Apple test runners report to Bazel."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from unittest.mock import patch

import apple_test_results


class AppleTestResults(unittest.TestCase):
    def report(self, cases, run_filter="", target_filter="", status=0, stopped=False, log="test log"):
        # The boundary with xcresulttool is its JSON on stdout.
        nodes = [{"nodeType": "Test Suite", "children": cases}]
        data = json.dumps({"testNodes": nodes}).encode()
        with tempfile.TemporaryDirectory() as directory, patch("subprocess.run") as tool:
            tool.return_value.stdout = data
            root, code = apple_test_results.report(
                "//app:tests", status, Path(directory), run_filter, target_filter, log, stopped=stopped
            )
        return root.find("testsuite"), code

    def test_named_tests_and_skips(self):
        cases = [
            {"nodeType": "Test Case", "nodeIdentifier": "Sheet/open()", "result": "Passed", "durationInSeconds": 0.2},
            {"nodeType": "Test Case", "nodeIdentifier": "Sheet/close()", "result": "Skipped"},
        ]
        suite, status = self.report(cases, target_filter="Module.Sheet,Sheet/open,Sheet/open(),-Sheet/close")
        self.assertEqual(status, 0)
        self.assertEqual(suite.get("tests"), "2")
        self.assertEqual(suite.get("skipped"), "1")
        self.assertEqual(suite.find("testcase").get("name"), "Sheet/open()")
        self.assertEqual(suite.find("testcase").get("time"), "0.2")
        self.assertIsNotNone(suite.find("testcase[@name='Sheet/close()']/skipped"))

    def test_skip_or_absent_test_does_not_satisfy_a_filter(self):
        cases = [
            {"nodeType": "Test Case", "nodeIdentifier": "Sheet/open()", "result": "Passed"},
            {"nodeType": "Test Case", "nodeIdentifier": "Sheet/close()", "result": "Skipped"},
        ]
        suite, status = self.report(cases, target_filter="Sheet/open(),Sheet/close(),Missing")
        self.assertEqual(status, 1)
        self.assertEqual([case.get("name") for case in suite.findall("testcase[error]")], ["Sheet/close()", "Missing"])

    def properties(self, suite):
        return [(p.get("name"), p.get("value")) for p in suite.findall("properties/property")]

    def test_an_unmatched_name_of_the_runs_filter_is_a_property_and_no_error(self):
        cases = [{"nodeType": "Test Case", "nodeIdentifier": "Sheet/open()", "result": "Passed"}]
        suite, status = self.report(cases, "Module.Sheet,Other")
        self.assertEqual(status, 0)
        self.assertEqual(suite.get("errors"), "0")
        self.assertEqual(
            self.properties(suite),
            [("matched_test_filter", "Module.Sheet"), ("unmatched_test_filter", "Other")],
        )

    def test_an_unmatched_name_of_the_targets_filter_is_an_error(self):
        cases = [{"nodeType": "Test Case", "nodeIdentifier": "Sheet/open()", "result": "Passed"}]
        suite, status = self.report(cases, "Sheet", "Missing")
        self.assertEqual(status, 1)
        self.assertEqual([case.get("name") for case in suite.findall("testcase[error]")], ["Missing"])
        self.assertEqual(self.properties(suite), [("matched_test_filter", "Sheet")])

    def test_the_runners_exit_for_an_empty_selection_passes_with_each_name_unmatched(self):
        log = "xcodebuild\nerror: no tests were executed, is the test bundle empty?\n"
        suite, status = self.report([], "Other,More", status=1, log=log)
        self.assertEqual(status, 0)
        self.assertEqual(suite.get("errors"), "0")
        self.assertEqual(
            self.properties(suite), [("unmatched_test_filter", "Other"), ("unmatched_test_filter", "More")]
        )

    def test_an_exit_of_1_with_no_cases_and_no_empty_selection_keeps_its_status(self):
        suite, status = self.report([], "Other", status=1)
        self.assertEqual(status, 1)
        self.assertIn("exited with code 1", suite.find("testcase/error").get("message"))

    def test_an_empty_selection_with_no_run_filter_is_still_an_error(self):
        log = "error: no tests were executed, is the test bundle empty?"
        suite, status = self.report([], status=1, log=log)
        self.assertEqual(status, 1)

    def test_failure_names_the_test_and_includes_the_assertion(self):
        case = {
            "nodeType": "Test Case",
            "nodeIdentifier": "Sheet/open()",
            "result": "Failed",
            "children": [
                {
                    "nodeType": "Failure Message",
                    "name": "Expected a visible sheet",
                    "sourceLocation": {"filePath": "Sheet.swift", "lineNumber": 42},
                }
            ],
        }
        suite, status = self.report([case], status=65)
        self.assertEqual(status, 65)
        self.assertEqual(suite.get("errors"), "0")
        self.assertEqual(suite.get("failures"), "1")
        self.assertEqual(suite.findtext("testcase/failure"), "Sheet.swift:42: Expected a visible sheet")

    def test_a_stopped_run_reports_the_cases_that_finished(self):
        cases = [{"nodeType": "Test Case", "nodeIdentifier": "Sheet/open()", "result": "Passed"}]
        suite, status = self.report(cases, "Sheet,Missing", status=143, stopped=True)
        self.assertEqual(status, 143)
        self.assertIsNotNone(suite.find("testcase[@name='Sheet/open()']"))
        self.assertIsNone(suite.find("testcase[@name='Missing']"))
        self.assertIn("time limit", suite.find("testcase[@name='runner']/error").get("message"))

    def test_empty_bundle_fails_even_if_xcode_succeeded(self):
        suite, status = self.report([])
        self.assertEqual(status, 1)
        self.assertEqual(suite.get("errors"), "1")

    def test_runner_failure_before_xcode_produces_results(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            log = root / "test.log"
            log.write_bytes(b"could not launch <app> & quit\x00\xff")
            xml = root / "test.xml"
            env = dict(
                os.environ,
                TEST_EXIT_CODE="65",
                TEST_XCRESULT_BUNDLE_PATH=str(root / "absent.xcresult"),
                TEST_LOG_FILE=str(log),
                XML_OUTPUT_FILE=str(xml),
            )
            result = subprocess.run([sys.executable, apple_test_results.__file__], env=env)
            self.assertEqual(result.returncode, 65)
            suite = ET.parse(xml).find("testsuite")
            self.assertEqual(suite.get("errors"), "1")
            self.assertIn("65", suite.find("testcase/error").get("message"))
            self.assertIn("could not launch <app> & quit", suite.findtext("system-out"))


if __name__ == "__main__":
    unittest.main()
