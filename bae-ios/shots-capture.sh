#!/usr/bin/env bash
# Takes the iOS shots: runs the baeShots UI test, which the `ios-shots-tests`
# step (bae-ios/test.sh --build-only --bundle baeShots) already compiled, on the
# booted simulator whose id is in BUILDS_SIMULATOR. The script compiles nothing,
# because the device builds leased for the run would sit idle while it did.
# One xcodebuild run takes every scene of the run: its CaptureSceneTests
# launches the shots host app (baeShotsHost) once, which shows each scene in
# bae's look, and the harness writes <board>@ios.png and <board>@ios.json.
# builds shots runs this script from the repo's top (`.app-build`'s
# `shots-capture ios` line) with the BUILDS_SHOTS_* variables, and with a
# TEST_RUNNER_ copy of each, which xcodebuild passes on to the test process
# under the plain name; builds holds the host's simulator lock and sets
# BUILDS_SIMULATOR. When the run fails, the script prints the path of the
# run's result bundle and keeps it, so the reason a test process died can be
# read there.
set -euo pipefail

if [[ -z "${BUILDS_SIMULATOR:-}" ]]; then
    echo "BUILDS_SIMULATOR names no simulator: take the shots with" >&2
    echo "builds app-build --shots, which sets it." >&2
    exit 2
fi

cd "$(dirname "$0")/.."
source scripts/xcode-trees.sh

# Same arguments as the step that compiled the tests, so xcodebuild finds its
# products.
xcodebuild_tests() {
    xcodebuild -project bae-ios/bae/bae.xcodeproj -scheme baeShots -configuration Debug \
        CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO ARCHS=arm64 \
        "${XCODE_IOS_ARGS[@]}" ${XCODE_JOBS_ARGS[@]+"${XCODE_JOBS_ARGS[@]}"} "$@"
}
RESULT="$(mktemp -d)/shots.xcresult"

if xcodebuild_tests -destination "id=$BUILDS_SIMULATOR" -resultBundlePath "$RESULT" \
    -only-testing:baeShots/CaptureSceneTests test-without-building; then
    rm -rf "$(dirname "$RESULT")"
else
    status=$?
    echo "shots-capture: the run failed; its result bundle is $RESULT" >&2
    exit "$status"
fi
