#!/usr/bin/env bash
# Runs the iOS app's tests on an iOS simulator: with no names, every test of
# the hosted tests (baeAppTests), which run inside the started app on the
# library this script writes, of the UI tests (baeUITests), which launch the
# app as it ships, and of BaeKit's view tests (baeKitTests), which launch no
# app; with names, only the named Swift test types (`Type` or `Type/test`) of
# one bundle, baeUITests unless `--bundle` names another. Fails when a name ran
# no tests: xcodebuild passes a filter that matches nothing, such as a file
# name.
#
# `--build-only` compiles the app and its tests for the generic simulator
# destination and runs nothing: `.app-build`'s `ios-tests` step.
#
# `--run-only` runs the tests a `--build-only` run already built, without
# compiling anything, from the test plan in the products folder alone
# (scripts/xcode-trees.sh), on the booted simulator whose id is in
# BUILDS_SIMULATOR:
# `builds app-build --test <Class>` sets it to the device that builds sets up
# on the host (`.app-build`'s `simulator ios` line), and CI to the device it
# creates. A run with no flag builds and then runs on that device too.
#
# Every test has a minute to finish (`-test-timeouts-enabled`), as in
# bae-macos/test.sh.
#
# `--bundle baeShots` (after the action flag) names the shots' UI test
# instead, which the `baeShots` scheme builds with the shots host app: the
# `ios-shots-tests` step compiles it with `--build-only` for a change to the
# scenes and for `builds app-build --test <Class>`, which then runs a class
# declared under bae-ios/bae/baeShots through `--run-only` (`.app-build`'s
# `test ios:shots` line). The `bae` scheme never builds either.
#
# Usage: bae-ios/test.sh [--bridge-built] [--build-only | --run-only] [--bundle baeAppTests|baeUITests|baeKitTests|baeShots] [<Type>[/<test>] ...]
set -euo pipefail

# --bridge-built: the app build's bridge step built the bridge already
# (`.app-build`'s macos-bridge and ios-bridge steps), so this run builds no
# bridge of its own.
BRIDGE_BUILT=false
if [[ "${1:-}" == "--bridge-built" ]]; then
    BRIDGE_BUILT=true
    shift
fi

ACTION=test
if [[ "${1:-}" == "--build-only" ]]; then
    ACTION=build-for-testing
    shift
elif [[ "${1:-}" == "--run-only" ]]; then
    ACTION=test-without-building
    shift
fi

BUNDLE_NAME=baeUITests
if [[ "${1:-}" == "--bundle" ]]; then
    case "${2:-}" in
    baeAppTests) BUNDLE_NAME=baeAppTests ;;
    baeUITests) ;;
    baeKitTests) BUNDLE_NAME=baeKitTests ;;
    baeShots) BUNDLE_NAME=baeShots ;;
    *)
        echo "--bundle takes baeAppTests, baeUITests, baeKitTests or baeShots" >&2
        exit 2
        ;;
    esac
    shift 2
fi
# The `bae` scheme tests baeAppTests, baeUITests and baeKitTests, and
# `baeShots` the shots'.
SCHEME=bae
[[ "$BUNDLE_NAME" == baeShots ]] && SCHEME=baeShots

if [[ "$ACTION" == build-for-testing && $# -ne 0 ]]; then
    echo "--build-only takes no test names" >&2
    exit 2
fi
if [[ "$ACTION" != build-for-testing && -z "${BUILDS_SIMULATOR:-}" ]]; then
    echo "BUILDS_SIMULATOR names no simulator: set it to the id of a booted iOS" >&2
    echo "simulator device, or run the tests with builds app-build --test." >&2
    exit 2
fi

cd "$(dirname "$0")/.."
./scripts/build-layout.sh
source scripts/xcode-trees.sh
source scripts/token.sh

ONLY_TESTING=()
for name in "$@"; do
    ONLY_TESTING+=("-only-testing:$BUNDLE_NAME/$name")
done

RESULTS="$(mktemp -d)"
trap 'rm -rf "$RESULTS"' EXIT
BUNDLE="$RESULTS/$BUNDLE_NAME.xcresult"

# The tests run only in the simulator, so the project's bridge step builds only
# that slice too.
export BAE_IOS_SIMULATOR_ONLY=YES

xcodebuild_tests() {
    xcodebuild -project bae-ios/bae/bae.xcodeproj -scheme "$SCHEME" -configuration Debug \
        CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO \
        "${XCODE_IOS_ARGS[@]}" "${XCODE_IOS_PACKAGES_ARGS[@]}" "${XCODE_INDEXED_ARGS[@]}" \
        ${XCODE_JOBS_ARGS[@]+"${XCODE_JOBS_ARGS[@]}"} "$@"
}

status=0
if [[ "$ACTION" != test-without-building ]]; then
    # The bridge first, which writes Features.xcconfig and the bindings the
    # project reads. The project lists the test files that existed when it was
    # last generated, so generate it from project.yml now: a test file added
    # since would not be built and would never run. The shots' targets
    # compile builds' shots harness, so write it first.
    if [[ "$BRIDGE_BUILT" == false ]]; then
        ./bae-bridge/build-ios.sh --simulator-only
    fi
    builds shots harness ios --into bae-ios/bae/shots-harness
    (cd bae-ios/bae && token xcodegen)
    xcode_resolve_packages bae-ios/bae/bae.xcodeproj "$XCODE_IOS_PACKAGES"
    # The xcframework's simulator slice is arm64 only (build-ios.sh), and a
    # generic destination builds every simulator architecture.
    xcodebuild_tests -destination 'generic/platform=iOS Simulator' ARCHS=arm64 build-for-testing
fi
# The library the app that hosts baeAppTests opens, at the path the `bae`
# scheme's test environment names (bae-ios/bae/project.yml), written before
# every run of that scheme. The tests read it, and each test that changes it
# changes only what no other test reads:
# - 16 albums by each of Ivo Dane and Mara Quill, enough to scroll the
#   grouped grid under Ivo Dane's heading, added first, so the
#   newest-first grid shows the others on top;
# - Paper Lanterns and Low Tide Hours, which the grid, Search and the album
#   page read;
# - Album To Delete, which the album page's test deletes;
# - the playlists Night Drive, whose entries a test moves, and Playlist To
#   Edit, which a test renames and deletes;
# - the playing album, added last, five tracks of 20 s of silence paused at
#   the start of the first, whose queue's last three tracks a test changes.
if [[ "$ACTION" != build-for-testing && "$SCHEME" == bae ]]; then
    rm -rf /tmp/bae-ios-app-tests
    mkdir -p /tmp/bae-ios-app-tests
    python3 - /tmp/bae-ios-app-tests <<'PYTHON'
import json
import sys
import wave

root = sys.argv[1]


def album(title, artist, tracks):
    return {"title": title, "artists": [artist], "tracks": tracks}


albums = [
    album(f"Album {number}", artist, ["Track 1", "Track 2"])
    for artist in ["Ivo Dane", "Mara Quill"]
    for number in range(1, 17)
] + [
    album("Paper Lanterns", "The Cold Assassins", ["First Light", "Lantern Song"]),
    album("Low Tide Hours", "Mara Quill", ["Harbor Lights", "Second Floor"]),
    album("Album To Delete", "Third Artist", ["Only Track"]),
]
playlists = [
    {
        "name": "Night Drive",
        "tracks": [
            {"album": "Low Tide Hours", "track": "Harbor Lights"},
            {"album": "Low Tide Hours", "track": "Second Floor"},
        ],
    },
    {
        "name": "Playlist To Edit",
        "tracks": [{"album": "Low Tide Hours", "track": "Harbor Lights"}],
    },
]
track_files = []
for number, title in enumerate(
    ["First Track", "Second Track", "Third Track", "Fourth Track", "Fifth Track"],
    start=1,
):
    # Silent CD audio: 44.1 kHz, 16 bits, two channels.
    path = f"{root}/{number:02d}.wav"
    with wave.open(path, "wb") as file:
        file.setnchannels(2)
        file.setsampwidth(2)
        file.setframerate(44100)
        file.writeframes(bytes(20 * 44100 * 4))
    track_files.append({"title": title, "file": path})
fixture = {
    "albums": albums,
    "playlists": playlists,
    "playing": {
        "title": "Album Title",
        "artists": ["Playing Artist"],
        "track_files": track_files,
        "track": 1,
        "position_ms": 0,
    },
}
with open(f"{root}/library.json", "w") as file:
    json.dump(fixture, file)
PYTHON
    # SwiftUI builds a screen's accessibility elements, which baeAppTests
    # read the screens through, only while the device asks apps for them,
    # as it does while an assistive technology runs. No XCUITest drives the
    # hosted run, so turn on the simulator's setting for it first. Apple
    # documents no such setting; the rule against undocumented defaults
    # (no-swizzling-or-monkeypatching) names this one as its exception.
    xcrun simctl bootstatus "$BUILDS_SIMULATOR" -b
    xcrun simctl spawn "$BUILDS_SIMULATOR" defaults write com.apple.Accessibility \
        ApplicationAccessibilityEnabled -bool true
fi
if [[ "$ACTION" != build-for-testing ]]; then
    # The run reads only the products folder, through the scheme's test plan,
    # so it needs neither the generated project nor the bridge's framework.
    PLAN="$(xcode_ios_test_plan "$SCHEME")"
    xcodebuild -xctestrun "$PLAN" -destination "id=$BUILDS_SIMULATOR" -resultBundlePath "$BUNDLE" \
        -test-timeouts-enabled YES -default-test-execution-time-allowance 60 \
        ${ONLY_TESTING[@]+"${ONLY_TESTING[@]}"} test-without-building || status=$?
fi

# A build that failed before testing leaves no bundle; its own status says so.
if [[ "$ACTION" != build-for-testing && -d "$BUNDLE" ]]; then
    token xcrun xcresulttool get test-results tests --path "$BUNDLE" > "$RESULTS/tests.json"
    python3 scripts/xcresult-tests-ran.py "$RESULTS/tests.json" --bundle "$BUNDLE_NAME" "$@" || status=1
fi
exit "$status"
