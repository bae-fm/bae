#!/usr/bin/env bash
# Takes the Mac shots: runs the baeShots test bundle, which the
# `macos-shots-tests` step (bae-macos/test.sh --build-only --bundle baeShots)
# already compiled, and whose CaptureSceneTests hands the harness every scene
# and bae's look; the harness writes <board>@macos.png and <board>@macos.json.
# builds shots runs this script from the repo's top (`.app-build`'s
# `shots-capture mac` line) with the BUILDS_SHOTS_* variables, and with a
# TEST_RUNNER_ copy of each, which xcodebuild passes on to the test process
# under the plain name. The script compiles nothing: the display builds
# prepared for the run would sit idle while it did.
set -euo pipefail

cd "$(dirname "$0")/.."
source scripts/xcode-trees.sh

# The arguments of bae-macos/test.sh's baeShots build, so xcodebuild finds the
# products that step built. The test has no per-test time limit: it takes every
# scene in one test.
cd bae-macos/bae
xcodebuild -project bae.xcodeproj -scheme baeShots -configuration Debug \
    CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO \
    "${XCODE_MACOS_SHOTS_ARGS[@]}" "${XCODE_MACOS_PACKAGES_ARGS[@]}" ${XCODE_JOBS_ARGS[@]+"${XCODE_JOBS_ARGS[@]}"} \
    -scmProvider system -disablePackageRepositoryCache -skipPackageUpdates \
    -disableAutomaticPackageResolution BAE_SKIP_RUST_BRIDGE=YES \
    -only-testing:baeShots/CaptureSceneTests test-without-building
