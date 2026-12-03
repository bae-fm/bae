#!/usr/bin/env bash
# Takes the iOS shots: runs the baeShots UI test, which the `ios-shots-tests`
# step (bae-ios/test.sh --build-only --bundle baeShots) already compiled, on the
# booted simulator whose id is in BUILDS_SIMULATOR. The script compiles nothing,
# because the devices builds leased for the run would sit idle while it did.
# Its CaptureSceneTests launches the shots host app (baeShotsHost), which shows
# each scene in bae's look, and
# the harness writes <board>@ios.png and <board>@ios.json. builds shots runs
# this script from the repo's top (`.app-build`'s `shots-capture ios` line)
# with the BUILDS_SHOTS_* variables, and with a TEST_RUNNER_ copy of each,
# which xcodebuild passes on to the test process under the plain name; builds
# holds the host's simulator lock and sets BUILDS_SIMULATOR, and when the run
# leases several of the host's devices, BUILDS_SIMULATORS, their ids comma
# separated. The script runs one baeShots test
# on each device at once, each taking its part of the scenes
# (BUILDS_SHOTS_SLICE, `<part>/<parts>`), so a run's scenes take a fraction of
# the time one device takes.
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
IFS=, read -r -a DEVICES <<<"${BUILDS_SIMULATORS:-$BUILDS_SIMULATOR}"
PARTS=${#DEVICES[@]}
RESULTS="$(mktemp -d)"
trap 'rm -rf "$RESULTS"' EXIT

PIDS=()
for ((i = 0; i < PARTS; i++)); do
    # Xcode passes each TEST_RUNNER_ variable to the test process under the
    # plain name.
    TEST_RUNNER_BUILDS_SHOTS_SLICE="$((i + 1))/$PARTS" BUILDS_SHOTS_SLICE="$((i + 1))/$PARTS" \
        xcodebuild_tests -destination "id=${DEVICES[$i]}" \
        -resultBundlePath "$RESULTS/part-$((i + 1)).xcresult" \
        -only-testing:baeShots/CaptureSceneTests test-without-building &
    PIDS+=($!)
done
status=0
for pid in "${PIDS[@]}"; do
    wait "$pid" || status=$?
done
exit "$status"
