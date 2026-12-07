#!/usr/bin/env bash
# Runs the iOS app's tests on an iOS simulator: with no names, every test of
# the UI tests (baeUITests), which launch the app as it ships, and of BaeKit's
# view tests (baeKitTests), which launch no app; with names, only the named
# Swift test types (`Type` or `Type/test`) of one bundle, baeUITests unless
# `--bundle` names another. Fails when a name ran no tests: xcodebuild passes a
# filter that matches nothing, such as a file name.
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
# Usage: bae-ios/test.sh [--build-only | --run-only] [--bundle baeUITests|baeKitTests|baeShots] [<Type>[/<test>] ...]
set -euo pipefail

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
    baeUITests) ;;
    baeKitTests) BUNDLE_NAME=baeKitTests ;;
    baeShots) BUNDLE_NAME=baeShots ;;
    *)
        echo "--bundle takes baeUITests, baeKitTests or baeShots" >&2
        exit 2
        ;;
    esac
    shift 2
fi
# The `bae` scheme tests baeUITests and baeKitTests, and `baeShots` the shots'.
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
        "${XCODE_IOS_ARGS[@]}" "${XCODE_INDEXED_ARGS[@]}" ${XCODE_JOBS_ARGS[@]+"${XCODE_JOBS_ARGS[@]}"} "$@"
}

status=0
if [[ "$ACTION" != test-without-building ]]; then
    # The bridge first, which writes Features.xcconfig and the bindings the
    # project reads. The project lists the test files that existed when it was
    # last generated, so generate it from project.yml now: a test file added
    # since would not be built and would never run. The shots' targets
    # compile builds' shots harness, so write it first.
    ./bae-bridge/build-ios.sh --simulator-only
    builds shots harness ios --into bae-ios/bae/shots-harness
    (cd bae-ios/bae && xcodegen)
    # The xcframework's simulator slice is arm64 only (build-ios.sh), and a
    # generic destination builds every simulator architecture.
    xcodebuild_tests -destination 'generic/platform=iOS Simulator' ARCHS=arm64 build-for-testing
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
    xcrun xcresulttool get test-results tests --path "$BUNDLE" > "$RESULTS/tests.json"
    python3 scripts/xcresult-tests-ran.py "$RESULTS/tests.json" --bundle "$BUNDLE_NAME" "$@" || status=1
fi
exit "$status"
