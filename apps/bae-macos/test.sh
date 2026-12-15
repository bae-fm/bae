#!/usr/bin/env bash
# Runs the macOS app's tests: with no names and no `--bundle`, the unit tests
# (baeTests, which open no window) and the UI tests (baeUITests); with `--bundle` and no names, every test of
# that bundle alone; with names, only the named Swift test types (`Type` or
# `Type/test`) of baeTests, or of the bundle `--bundle` names. Fails
# when a name ran no tests: xcodebuild passes a filter that matches nothing, such as a
# file name.
#
# A run builds only the scheme of the bundle it runs: the `bae` scheme (the app,
# baeTests and baeUITests) in the unsigned tree, or with `--bundle baeShots`
# the `baeShots` scheme (the screenshot scenes) in the shots tree
# (scripts/xcode-trees.sh). Each scheme compiles the app in its own tree, so a
# run that compiled both would take twice as long as one that compiles the
# scheme it runs.
#
# `--build-only` compiles that scheme and stops, running nothing: the check
# after a change to a bridge shape or Swift code, which `run.sh` alone misses
# because it never builds the test target. `.app-build`'s `macos-tests` step
# compiles the `bae` scheme with it, and its `macos-shots-tests` step the
# `baeShots` scheme, for a change to the scenes.
#
# `--run-only` runs the tests a `--build-only` run already built, without
# compiling anything: the `macos-tests-run` step of `.app-build` follows the
# `macos-tests` step with it.
#
# Every test but baeShots' one has a minute to finish (`-test-timeouts-enabled`): a test that
# runs past it is killed, reported failed by name, and the run goes on with the
# rest. XCTest rounds an allowance up to whole minutes, so 60 is the least there
# is. A test that legitimately needs longer sets `executionTimeAllowance` itself
# (the UI tests would, in `setUp`).
#
# `--bundle baeShots` (after the action flag) names the tests of the shot
# scenes' bundle instead: `builds app-build --test <Class>` builds that bundle
# with the `macos-shots-tests` step and runs a class declared under
# apps/bae-macos/bae/TestModules/baeShots through `--run-only` (`.app-build`'s
# `test mac:shots` line), since the `bae` scheme never runs that bundle and the
# `macos-tests` step never builds it.
# `--bundle baeAppTests` names the tests that open or use a window (the album
# grid's motion tests, and the focus, key, click, menu and accessibility tests),
# which run inside one fully started bae of the `baeApp` scheme, each in a
# window of its own on a virtual display: `builds app-build --test <Class>` runs
# a class declared under
# apps/bae-macos/bae/TestModules/baeAppTests through it (`.app-build`'s
# `test mac:app` line), on a build host only. Before the run this script
# writes the library the host opens under /tmp/bae-app-tests: 40 albums of 8
# tracks, the oldest of 60, and a watched folder of 200 import candidates.
# `--bundle baeAppPlayingTests`, `--bundle baeAppClosingTests`, `--bundle
# baeAppShortLibraryTests` and `--bundle baeAppLibraryChangeTests` name the tests
# that need a bae of their own: the first opens on a library playing an album
# and restores its playback (the `baeAppPlaying` scheme and the `test
# mac:app-playing` line), the second closes its library (the `baeApp` scheme and
# the `test mac:app-closing` line), the third opens a library of the first six of
# those albums, a list shorter than two screens (the `baeAppShortLibrary` scheme
# and the `test mac:app-short` line), and the fourth needs a library the other
# tests cannot share, which it changes, such as by deleting an album, or which
# holds an album that several artists share or an album of twelve discs (the
# `baeApp` scheme and the `test mac:app-library-change` line).
# `--bundle baeUITests` names the UI tests, which the `bae` scheme builds with
# baeTests: `builds app-build --test <Class>` runs a class declared under
# apps/bae-macos/bae/TestModules/baeUITests through it (`.app-build`'s
# `test mac:ui` line), on a build host only, since the UI tests open the app's
# windows.
#
# Usage: apps/bae-macos/test.sh [--bridge-built] [--build-only | --run-only] [--bundle baeTests|baeAppTests|baeAppPlayingTests|baeAppClosingTests|baeAppShortLibraryTests|baeAppLibraryChangeTests|baeUITests|baeShots] [<Type>[/<test>] ...]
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

BUNDLE_NAME=baeTests
BUNDLE_NAMED=false
if [[ "${1:-}" == "--bundle" ]]; then
    BUNDLE_NAMED=true
    case "${2:-}" in
    baeTests) ;;
    baeAppTests) BUNDLE_NAME=baeAppTests ;;
    baeAppPlayingTests) BUNDLE_NAME=baeAppPlayingTests ;;
    baeAppClosingTests) BUNDLE_NAME=baeAppClosingTests ;;
    baeAppShortLibraryTests) BUNDLE_NAME=baeAppShortLibraryTests ;;
    baeAppLibraryChangeTests) BUNDLE_NAME=baeAppLibraryChangeTests ;;
    baeUITests) BUNDLE_NAME=baeUITests ;;
    baeShots) BUNDLE_NAME=baeShots ;;
    *)
        echo "--bundle takes baeTests, baeAppTests, baeAppPlayingTests, baeAppClosingTests, baeAppShortLibraryTests, baeAppLibraryChangeTests, baeUITests or baeShots" >&2
        exit 2
        ;;
    esac
    shift 2
fi

if [[ "$ACTION" == build-for-testing && $# -ne 0 ]]; then
    echo "--build-only takes no test names" >&2
    exit 2
fi

cd "$(dirname "$0")/../.."
source scripts/xcode-trees.sh

# The project lists the test files that existed when it was last generated, so
# generate it from project.yml now: a test file added since would not be built
# and would never run. The test bundles compile builds' shots harness, so write
# it first.
builds shots harness mac --into apps/bae-macos/bae/shots-harness
(cd apps/bae-macos/bae && xcodegen)

# The scheme's pre-action rebuilds the bridge with these features; unset, it
# would build its full-feature default anyway, so name it to match run.sh.
export BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:-oauth-providers,cloudkit,cast}"

ONLY_TESTING=()
for name in "$@"; do
    ONLY_TESTING+=("-only-testing:$BUNDLE_NAME/$name")
done

# A run that names its bundle and no tests runs that bundle alone. The
# `macos-tests-run` step runs baeTests; the UI tests run in CI
# and in a plain `test.sh` run (the `macos-tests-all` step).
if [[ "$ACTION" != build-for-testing && ${#ONLY_TESTING[@]} -eq 0 ]]; then
    if [[ "$BUNDLE_NAMED" == true ]]; then
        ONLY_TESTING=("-only-testing:$BUNDLE_NAME")
    elif [[ "$ACTION" == test-without-building ]]; then
        ONLY_TESTING=("-only-testing:baeTests")
    fi
fi

# BAE_TEST_RESULTS names a folder that keeps the run's result bundle, such as
# CI's, which uploads it when a test fails; any other run removes its own.
if [[ -n "${BAE_TEST_RESULTS:-}" ]]; then
    RESULTS="$BAE_TEST_RESULTS"
    mkdir -p "$RESULTS"
else
    RESULTS="$(mktemp -d)"
    trap 'rm -rf "$RESULTS"' EXIT
fi
BUNDLE="$RESULTS/$BUNDLE_NAME.xcresult"

# Each scheme's pre-action would build the bridge again (cargo's checks of four
# builds, the generators, the staticlib copy), so build it once here and tell
# both xcodebuilds to skip their pre-action. A run that only runs tests builds
# nothing.
if [[ "$ACTION" != test-without-building && "$BRIDGE_BUILT" == false ]]; then
    CONFIGURATION=Debug ./bae-macos/prepare-build.sh
fi

# The bundle is the first argument: baeTests and baeUITests build
# and run the `bae` scheme (which holds both) in the unsigned tree, and baeShots the
# `baeShots` scheme in the shots tree.
xcodebuild_tests() {
    local scheme tree index=("${XCODE_INDEXED_ARGS[@]}")
    case "$1" in
    baeTests | baeUITests) scheme=bae tree=("${XCODE_MACOS_UNSIGNED_ARGS[@]}") ;;
    baeAppTests | baeAppClosingTests | baeAppLibraryChangeTests) scheme=baeApp tree=("${XCODE_MACOS_UNSIGNED_ARGS[@]}") ;;
    baeAppPlayingTests) scheme=baeAppPlaying tree=("${XCODE_MACOS_UNSIGNED_ARGS[@]}") ;;
    baeAppShortLibraryTests) scheme=baeAppShortLibrary tree=("${XCODE_MACOS_UNSIGNED_ARGS[@]}") ;;
    baeShots)
        scheme=baeShots tree=("${XCODE_MACOS_SHOTS_ARGS[@]}")
        index=(${XCODE_INDEX_ARGS[@]+"${XCODE_INDEX_ARGS[@]}"})
        ;;
    esac
    shift
    xcodebuild -project apps/bae-macos/bae/bae.xcodeproj -scheme "$scheme" -configuration Debug \
        CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO \
        "${tree[@]}" "${XCODE_MACOS_PACKAGES_ARGS[@]}" ${XCODE_JOBS_ARGS[@]+"${XCODE_JOBS_ARGS[@]}"} ${index[@]+"${index[@]}"} \
        BAE_SKIP_RUST_BRIDGE=YES "$@"
}

# Xcode makes the UI tests' runner by copying its own XCTRunner app, which Apple
# signed, and adding the test bundle, its frameworks and an Info.plist. With
# signing off it never signs the result, so the runner's signature no longer
# matches its contents. Files built on the person's Mac carry macOS's
# provenance mark, so Gatekeeper checks the runner as it launches, finds an
# Apple-signed app whose contents changed, and holds it at a prompt saying it is
# damaged: the runner never gets past dyld, and xcodebuild reports it "hung
# before establishing connection". Signed ad hoc, as the linker signs bae.app,
# the runner launches.
#
# Once an Apple-signed runner has been launched, macOS refuses codesign's writes
# into it ("System Policy: codesign deny file-write-create" in the unified log),
# so the runner is deleted before the build and Xcode's fresh copy is signed.
UI_TEST_RUNNER="$XCODE_MACOS_UNSIGNED_TREE/Build/Products/Debug/baeUITests-Runner.app"

status=0
if [[ "$ACTION" != test-without-building ]]; then
    xcode_resolve_packages apps/bae-macos/bae/bae.xcodeproj "$XCODE_MACOS_PACKAGES"
    if [[ "$BUNDLE_NAME" == baeShots ]]; then
        xcodebuild_tests baeShots build-for-testing
    elif [[ "$BUNDLE_NAME" == baeApp*Tests ]]; then
        # Every scheme of the started bae, since each runs the bundles it
        # names.
        xcodebuild_tests baeAppTests build-for-testing
        xcodebuild_tests baeAppPlayingTests build-for-testing
        xcodebuild_tests baeAppShortLibraryTests build-for-testing
    else
        rm -rf "$UI_TEST_RUNNER"
        xcodebuild_tests baeTests build-for-testing
        codesign --force --sign - "$UI_TEST_RUNNER"
    fi
fi
# The `baeApp` schemes start the host app on the library under
# /tmp/bae-app-tests that apps/bae-macos/app-tests-library.py writes for the bundle.
if [[ "$ACTION" != build-for-testing && "$BUNDLE_NAME" == baeApp*Tests ]]; then
    python3 apps/bae-macos/app-tests-library.py /tmp/bae-app-tests "$BUNDLE_NAME"
fi
if [[ "$ACTION" != build-for-testing ]]; then
    TESTS_STARTED=$SECONDS
    # baeShots' one test draws every scene, so no limit for one test holds it.
    limit=(-test-timeouts-enabled YES -default-test-execution-time-allowance 60)
    [[ "$BUNDLE_NAME" == baeShots ]] && limit=()
    xcodebuild_tests "$BUNDLE_NAME" -resultBundlePath "$BUNDLE" \
        ${limit[@]+"${limit[@]}"} \
        ${ONLY_TESTING[@]+"${ONLY_TESTING[@]}"} test-without-building || status=$?
fi

# A build that failed before testing leaves no bundle; its own status says so.
if [[ "$ACTION" != build-for-testing && -d "$BUNDLE" ]]; then
    xcrun xcresulttool get test-results tests --path "$BUNDLE" > "$RESULTS/tests.json"
    python3 scripts/xcresult-tests-ran.py "$RESULTS/tests.json" --bundle "$BUNDLE_NAME" "$@" || status=1
fi

# A person who clicks or types on this Mac while its test windows are open
# changes what the tests see, and their tests fail for it. macOS counts the
# time since the last mouse or keyboard input (IOHIDSystem's HIDIdleTime, in
# nanoseconds); input sent to a window with `sendEvent` does not reset it, but
# baeUITests moves the real pointer, so its runs get no note.
if [[ "$ACTION" != build-for-testing && $status -ne 0 && "$BUNDLE_NAME" != baeUITests ]]; then
    idle_ns=$(ioreg -c IOHIDSystem | awk '/HIDIdleTime/ { print $NF; exit }')
    ran=$((SECONDS - TESTS_STARTED))
    if [[ -n "$idle_ns" ]] && ((idle_ns / 1000000000 < ran)); then
        echo "NOTE: someone used this Mac's mouse or keyboard $((idle_ns / 1000000000)) s ago, during the ${ran} s test run. That input can fail tests that open windows: rerun the failing tests with nobody at the Mac before you treat a failure as a bug." >&2
    fi
fi
exit "$status"
