#!/bin/bash
# Prints the UDID of the simulator device builds leased to the test, for
# rules_apple's test runner to run the tests on. builds sets BUILDS_SIMULATOR
# for a test whose environment names a device type (BUILDS_SIMULATOR_TYPE).
set -euo pipefail

if [[ -z "${BUILDS_SIMULATOR:-}" ]]; then
    echo "BUILDS_SIMULATOR names no simulator device: the test sets BUILDS_SIMULATOR_TYPE and runs through builds bazel" >&2
    exit 1
fi
echo "$BUILDS_SIMULATOR"
