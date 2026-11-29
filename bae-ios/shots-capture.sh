#!/usr/bin/env bash
# Takes the iOS shots: builds the bridge, writes builds' shots harness and
# generates the Xcode project, then runs the baeShots UI test on the booted
# simulator whose id is in BUILDS_SIMULATOR. Its CaptureSceneTests launches
# the shots host app (baeShotsHost), which shows each scene in bae's look, and
# the harness writes <board>@ios.png and <board>@ios.json. builds shots runs
# this script from the repo's top (`.app-build`'s `shots-capture ios` line)
# with the BUILDS_SHOTS_* variables, and with a TEST_RUNNER_ copy of each,
# which xcodebuild passes on to the test process under the plain name; builds
# holds the host's simulator lock and sets BUILDS_SIMULATOR.
set -euo pipefail

if [[ -z "${BUILDS_SIMULATOR:-}" ]]; then
    echo "BUILDS_SIMULATOR names no simulator: take the shots with" >&2
    echo "builds app-build --shots, which sets it." >&2
    exit 2
fi

cd "$(dirname "$0")/.."
./scripts/build-layout.sh
./bae-bridge/build-ios.sh
builds shots harness ios --into bae-ios/bae/shots-harness
(cd bae-ios/bae && xcodegen)
source scripts/xcode-trees.sh

# The xcframework's simulator slice is arm64 only (build-ios.sh).
xcodebuild -project bae-ios/bae/bae.xcodeproj -scheme baeShots -configuration Debug \
    CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO ARCHS=arm64 \
    "${XCODE_IOS_ARGS[@]}" -destination "id=$BUILDS_SIMULATOR" \
    -only-testing:baeShots/CaptureSceneTests test
