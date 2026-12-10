#!/bin/bash
# Prints the UDID of the simulator device that builds keeps booted, builds-1,
# for rules_apple's test runner to run the tests on. It never creates or
# boots a device: when builds-1 is missing or shut down, the run fails.
set -euo pipefail

name=builds-1
line="$(xcrun simctl list devices | grep -E "^ +$name \(" || true)"
if [[ -z "$line" ]]; then
    echo "no simulator device is named $name" >&2
    exit 1
fi
if [[ "$line" != *"(Booted)"* ]]; then
    echo "the simulator device $name is not booted: $line" >&2
    exit 1
fi
echo "$line" | sed -E 's/^.*\(([0-9A-F-]{36})\).*$/\1/'
