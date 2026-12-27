#!/bin/bash
# The start of the hosted tests' runner (mac_runner.bzl): it runs the tests on
# this Mac, whose iPhone app moves its window onto the virtual display that
# `builds-next` leases to the action (apple_test_runner.template.sh). rules_apple's
# iOS runner follows.
set -euo pipefail

# UIKit and SwiftUI build the accessibility elements that the tests read while
# ApplicationAccessibilityEnabled of com.apple.Accessibility is on as the app
# starts. The run turns that undocumented setting on for its app alone, with a
# launch argument, which comes before the Mac user's own value. Apple documents
# no setting or API that turns the elements on for tests inside the app: the
# XCUITest driver reads them from another process, which cannot reach the fake
# core or count the app's view bodies. The user's own value does not last:
# macOS's UIKitSystem, which starts with an iPhone app when it is not running,
# turns it off. The argument's value is a property list boolean because the
# text YES reads as off.
set -- \
    "--destination=platform=macOS,arch=arm64,variant=Designed for iPad" \
    "--command_line_args=-ApplicationAccessibilityEnabled,<true/>" \
    "$@"

