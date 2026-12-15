#!/bin/bash
# The start of the hosted tests' runner (mac_runner.bzl): it adds the virtual
# display that the iPhone app on this Mac moves its window onto, so the run
# never shows on the person's displays, names it to the tests, and runs them
# on this Mac. rules_apple's iOS runner follows.
set -euo pipefail

hosted_display_dir="$(mktemp -d "${TEST_TMPDIR:-${TMPDIR:-/tmp}}/hosted-display.XXXXXX")"
mkfifo "$hosted_display_dir/input" "$hosted_display_dir/id"
# The display lasts until this script ends, which closes its input.
"$TEST_SRCDIR/_main/@@HOSTED_TESTS_DISPLAY_PROGRAM@@" < "$hosted_display_dir/input" > "$hosted_display_dir/id" &
exec 3> "$hosted_display_dir/input"
BAE_HOSTED_TESTS_DISPLAY=""
read -r BAE_HOSTED_TESTS_DISPLAY < "$hosted_display_dir/id" || true
if [[ -z "$BAE_HOSTED_TESTS_DISPLAY" ]]; then
    echo "apps/bae-ios/hosted-tests-display.swift added no display for the run." >&2
    exit 1
fi
# xcodebuild passes each TEST_RUNNER_ variable to the tests without the prefix.
export TEST_RUNNER_BAE_HOSTED_TESTS_DISPLAY="$BAE_HOSTED_TESTS_DISPLAY"

set -- "--destination=platform=macOS,arch=arm64,variant=Designed for iPad" "$@"

