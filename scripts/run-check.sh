#!/bin/sh
# run-check.sh <program> <argument>...
#
# Runs a check's program from the top of the test's runfiles, which hold
# exactly the files the check reads (scripts/BUILD.bazel). It writes the
# test's report itself (XML_OUTPUT_FILE), so that Bazel runs no second action
# to write it.
"$@"
status=$?
if [ -n "${XML_OUTPUT_FILE:-}" ]; then
    if [ "$status" -eq 0 ]; then failures=0; failure=""; else failures=1; failure="<failure message=\"exit $status\"/>"; fi
    printf '<?xml version="1.0" encoding="UTF-8"?>\n<testsuites><testsuite name="%s" tests="1" failures="%s"><testcase name="%s">%s</testcase></testsuite></testsuites>\n' \
        "$TEST_TARGET" "$failures" "$TEST_TARGET" "$failure" >"$XML_OUTPUT_FILE"
fi
exit "$status"
