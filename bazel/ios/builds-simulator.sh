#!/bin/bash
# Prepare the assigned simulator for the test. rules_apple takes its UDID
# from stdout. The Xcode test script already has the same UDID.
set -euo pipefail

if [[ -z "${BUILDS_SIMULATOR:-}" ]]; then
    echo "BUILDS_SIMULATOR names no simulator device: the test sets BUILDS_SIMULATOR_TYPE and runs through builds-next bazel" >&2
    exit 1
fi

# Hosted tests and screenshots read the tree without a UI test driver.
# UIKit needs the setting on this simulator before the host starts.
if [[ "${BAE_SIMULATOR_ACCESSIBILITY:-}" == 1 ]]; then
    xcrun simctl spawn "$BUILDS_SIMULATOR" defaults write com.apple.Accessibility \
        ApplicationAccessibilityEnabled -bool true >&2
fi
echo "$BUILDS_SIMULATOR"
