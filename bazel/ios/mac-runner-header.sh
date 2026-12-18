#!/bin/bash
# The start of the hosted tests' runner (mac_runner.bzl): it runs the tests on
# this Mac, whose iPhone app moves its window onto the virtual display that
# builds leases to the action (apple_test_runner.template.sh). rules_apple's
# iOS runner follows.
set -euo pipefail

set -- "--destination=platform=macOS,arch=arm64,variant=Designed for iPad" "$@"

