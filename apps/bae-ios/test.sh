#!/usr/bin/env bash
# Runs the iOS app's tests: with no names and no `--bundle`, every test of the
# hosted tests (baeAppTests), which run inside the started app on the library
# their bundle carries, of the UI tests (baeUITests), which launch the app as it
# ships, and of BaeKit's view tests (baeKitTests), which launch no app. The
# hosted tests run on this Mac, or on an iOS simulator with
# `--hosted-in-simulator`, and the others on an iOS simulator. With names,
# only the named Swift test types (`Type` or `Type/test`) of one bundle,
# baeUITests unless `--bundle` names another. Fails when a name ran no tests:
# xcodebuild passes a filter that matches nothing, such as a file name.
#
# The hosted tests run by default in the iPhone app on this Mac ("My Mac
# (Designed for iPad)"), with no simulator: a hosted test takes tens to hundreds
# of milliseconds there, and the run boots no device. The build signs the app
# with the developer team that apps/bae-macos/bae/Signing.local.xcconfig names, since
# this Mac installs no unsigned iOS app, and with no entitlements, since the
# team's wildcard profile signs no iCloud container and a hosted test's launch
# keeps its keys in an in-memory keychain. On a Mac whose checkout names no such
# team, a run that includes the hosted tests fails.
#
# `--hosted-in-simulator` (the first flag, or after `--bridge-built`) runs the
# hosted tests in the simulator instead, with no signing and no registered
# device: the iOS release on GitHub (test-ios.yml) uses it, since a GitHub Mac
# is on no development profile. Both builds of one run take the flag.
#
# `--build-only` compiles the app and its tests and runs nothing: with no
# `--bundle`, the hosted tests for this Mac and the other bundles for the generic
# simulator destination (`.app-build`'s `ios-tests` step), and with `--bundle
# baeAppTests` the hosted tests alone (its `ios-app-tests` step).
#
# `--run-only` runs the tests a `--build-only` run already built, without
# compiling anything, from the test plan in the products folder alone
# (scripts/xcode-trees.sh): the hosted tests on this Mac, and the others on the
# booted simulator whose id is in BUILDS_SIMULATOR. `builds app-build --test
# <Class>` sets it to the device that builds sets up on the host (`.app-build`'s
# `simulator ios` line). A run with no flag
# builds and then runs the same way.
#
# The test runner sets a minute per test (`-test-timeouts-enabled`) for bundles
# other than baeShots.
#
# `--bundle baeShots` (after the action flag) names the shots' UI test
# instead, which the `baeShots` scheme builds with the shots host app: the
# `ios-shots-tests` step compiles it with `--build-only` for a change to the
# scenes and for `builds app-build --test <Class>`, which then runs a class
# declared under apps/bae-ios/bae/TestModules/baeShots through `--run-only` (`.app-build`'s
# `test ios:shots` line). No other scheme builds either.
#
# Usage: apps/bae-ios/test.sh [--bridge-built] [--hosted-in-simulator] [--build-only | --run-only] [--bundle baeAppTests|baeUITests|baeKitTests|baeShots] [<Type>[/<test>] ...]
set -euo pipefail

# --bridge-built: the app build's bridge step built the bridge already
# (`.app-build`'s macos-bridge and ios-bridge steps), so this run builds no
# bridge of its own.
BRIDGE_BUILT=false
if [[ "${1:-}" == "--bridge-built" ]]; then
    BRIDGE_BUILT=true
    shift
fi

HOSTED_IN_SIMULATOR=false
if [[ "${1:-}" == "--hosted-in-simulator" ]]; then
    HOSTED_IN_SIMULATOR=true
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

# The bundle a named run runs; empty for the run of every bundle.
BUNDLE_NAME=""
if [[ "${1:-}" == "--bundle" ]]; then
    case "${2:-}" in
    baeAppTests | baeUITests | baeKitTests | baeShots) BUNDLE_NAME="$2" ;;
    *)
        echo "--bundle takes baeAppTests, baeUITests, baeKitTests or baeShots" >&2
        exit 2
        ;;
    esac
    shift 2
fi
[[ -z "$BUNDLE_NAME" && $# -ne 0 ]] && BUNDLE_NAME=baeUITests

if [[ "$ACTION" == build-for-testing && $# -ne 0 ]]; then
    echo "--build-only takes no test names" >&2
    exit 2
fi

# The schemes the run builds and runs: `bae` holds baeUITests and
# baeKitTests, `baeAppTests` the hosted tests and `baeShots` the shots'.
# The `baeAppTests` scheme runs on this Mac, and the others on a simulator.
case "$BUNDLE_NAME" in
"") SCHEMES=(bae baeAppTests) ;;
baeAppTests) SCHEMES=(baeAppTests) ;;
baeShots) SCHEMES=(baeShots) ;;
*) SCHEMES=(bae) ;;
esac
ON_MAC=false
[[ " ${SCHEMES[*]} " == *" baeAppTests "* && "$HOSTED_IN_SIMULATOR" == false ]] && ON_MAC=true
ON_SIMULATOR=false
[[ "$BUNDLE_NAME" != baeAppTests || "$HOSTED_IN_SIMULATOR" == true ]] && ON_SIMULATOR=true

if [[ "$ACTION" != build-for-testing && "$ON_SIMULATOR" == true && -z "${BUILDS_SIMULATOR:-}" ]]; then
    echo "BUILDS_SIMULATOR names no simulator: set it to the id of a booted iOS" >&2
    echo "simulator device, or run the tests with builds app-build --test." >&2
    exit 2
fi

cd "$(dirname "$0")/../.."
source scripts/xcode-trees.sh

ONLY_TESTING=()
for name in "$@"; do
    ONLY_TESTING+=("-only-testing:$BUNDLE_NAME/$name")
done

RESULTS="$(mktemp -d)"
trap 'rm -rf "$RESULTS"' EXIT

# The iPhone app on this Mac needs the bridge's device slice. A run only in the
# simulator builds only the simulator's slice.
if [[ "$ON_MAC" == true ]]; then
    MAC_DESTINATION='platform=macOS,arch=arm64,variant=Designed for iPad'
    SIGNING=apps/bae-macos/bae/Signing.local.xcconfig
    if [[ ! -f "$SIGNING" ]]; then
        echo "$SIGNING is missing: it names the developer team that signs the iPhone" >&2
        echo "app the hosted tests run in on this Mac, which installs no unsigned app." >&2
        exit 2
    fi
    # An empty setting leaves Xcode checking the profile against the
    # project's entitlements, so the build signs with an empty file, at a path
    # that stays the same from one build to the next.
    ENTITLEMENTS="$XCODE_IOS_TREE/none.entitlements"
    mkdir -p "$XCODE_IOS_TREE"
    printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' \
        '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">' \
        '<plist version="1.0"><dict/></plist>' > "$ENTITLEMENTS"
    MAC_BUILD_ARGS=(
        -destination "$MAC_DESTINATION" -xcconfig "$SIGNING"
        CODE_SIGN_STYLE=Automatic CODE_SIGN_ENTITLEMENTS="$ENTITLEMENTS"
        TARGETED_DEVICE_FAMILY=1 SUPPORTS_MAC_DESIGNED_FOR_IPHONE_IPAD=YES
    )
fi
# A run that needs no device slice builds only the simulator's.
if [[ "$ON_MAC" == false ]]; then
    export BAE_IOS_SIMULATOR_ONLY=YES
fi
# The xcframework's simulator slice is arm64 only (build-ios.sh), and a generic
# destination builds every simulator architecture.
SIMULATOR_BUILD_ARGS=(
    -destination 'generic/platform=iOS Simulator' ARCHS=arm64
    CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO
)

status=0
if [[ "$ACTION" != test-without-building ]]; then
    # The bridge first, which writes Features.xcconfig and the bindings the
    # project reads. The project lists the test files that existed when it was
    # last generated, so generate it from project.yml now: a test file added
    # since would not be built and would never run. The shots' targets
    # compile builds' shots harness, so write it first.
    if [[ "$BRIDGE_BUILT" == false ]]; then
        if [[ "$ON_MAC" == true ]]; then
            ./bae-bridge/build-ios.sh
        else
            ./bae-bridge/build-ios.sh --simulator-only
        fi
    fi
    builds shots harness ios --into apps/bae-ios/bae/shots-harness
    (cd apps/bae-ios/bae && xcodegen)
    xcode_resolve_packages apps/bae-ios/bae/bae.xcodeproj "$XCODE_IOS_PACKAGES"
    for scheme in "${SCHEMES[@]}"; do
        if [[ "$scheme" == baeAppTests && "$ON_MAC" == true ]]; then
            build_args=("${MAC_BUILD_ARGS[@]}")
        else
            build_args=("${SIMULATOR_BUILD_ARGS[@]}")
        fi
        xcodebuild -project apps/bae-ios/bae/bae.xcodeproj -scheme "$scheme" -configuration Debug \
            "${XCODE_IOS_ARGS[@]}" "${XCODE_IOS_PACKAGES_ARGS[@]}" "${XCODE_INDEXED_ARGS[@]}" \
            ${XCODE_JOBS_ARGS[@]+"${XCODE_JOBS_ARGS[@]}"} "${build_args[@]}" build-for-testing
    done
    # The program that adds the run's virtual display (below), built with the
    # shots harness's display, into the products folder that the run reads.
    if [[ "$ON_MAC" == true ]]; then
        HARNESS="$XCODE_IOS_TREE/hosted-tests-display-harness"
        builds shots harness mac --into "$HARNESS"
        xcrun --sdk macosx swiftc -swift-version 6 -o "$XCODE_IOS_PRODUCTS/hosted-tests-display" \
            apps/bae-ios/hosted-tests-display.swift "$HARNESS/ShotDisplay.swift" \
            "$HARNESS/ShotDisplaySerial.swift" "$HARNESS/NSScreen+ShotDisplayNumber.swift" \
            "$HARNESS/Wait.swift" "$HARNESS/HangGuard.swift"
    fi
fi
# SwiftUI builds a screen's accessibility elements, which baeAppTests read the
# screens through, only while the device asks apps for them, as it does while
# an assistive technology runs. No XCUITest drives the hosted run, so turn on
# the simulator's setting for it first. Apple documents no such setting; the
# rule against undocumented defaults (no-swizzling-or-monkeypatching) names
# this one as its exception.
if [[ "$ACTION" != build-for-testing && "$HOSTED_IN_SIMULATOR" == true && " ${SCHEMES[*]} " == *" baeAppTests "* ]]; then
    xcrun simctl bootstatus "$BUILDS_SIMULATOR" -b
    xcrun simctl spawn "$BUILDS_SIMULATOR" defaults write com.apple.Accessibility \
        ApplicationAccessibilityEnabled -bool true
fi
# The iPhone app on this Mac moves its window onto a virtual display that
# apps/bae-ios/hosted-tests-display.swift, built above, adds and keeps until this
# script ends, which closes its input, so the run never shows on the person's
# displays.
# The app reads the display's ID from TEST_RUNNER_BAE_HOSTED_TESTS_DISPLAY,
# which xcodebuild passes to the test process as BAE_HOSTED_TESTS_DISPLAY.
if [[ "$ACTION" != build-for-testing && "$ON_MAC" == true ]]; then
    mkfifo "$RESULTS/display-input" "$RESULTS/display-id"
    "$XCODE_IOS_PRODUCTS/hosted-tests-display" \
        < "$RESULTS/display-input" > "$RESULTS/display-id" &
    exec 3> "$RESULTS/display-input"
    display=""
    read -r display < "$RESULTS/display-id" || true
    if [[ -z "$display" ]]; then
        echo "apps/bae-ios/hosted-tests-display.swift added no display for the run." >&2
        exit 1
    fi
    export TEST_RUNNER_BAE_HOSTED_TESTS_DISPLAY="$display"
fi
if [[ "$ACTION" != build-for-testing ]]; then
    for scheme in "${SCHEMES[@]}"; do
        # The run reads only the products folder, through the scheme's test
        # plan, so it needs neither the generated project nor the bridge's
        # framework.
        bundle="$RESULTS/$scheme.xcresult"
        runner=(xcodebuild)
        if [[ "$scheme" == baeAppTests && "$ON_MAC" == true ]]; then
            plan="$(xcode_ios_test_plan "$scheme" mac)"
            destination="$MAC_DESTINATION"
            runner=(python3 bazel/apple_test_focus.py iphone xcodebuild)
        else
            plan="$(xcode_ios_test_plan "$scheme")"
            destination="id=$BUILDS_SIMULATOR"
        fi
        # baeShots' one test draws every scene, so no limit for one test
        # holds it.
        limit=(-test-timeouts-enabled YES -default-test-execution-time-allowance 60)
        [[ "$scheme" == baeShots ]] && limit=()
        "${runner[@]}" -xctestrun "$plan" -destination "$destination" -resultBundlePath "$bundle" \
            ${limit[@]+"${limit[@]}"} \
            ${ONLY_TESTING[@]+"${ONLY_TESTING[@]}"} test-without-building || status=$?
        # A run that failed before testing leaves no bundle; its own status
        # says so.
        # The run of every test checks that each scheme ran a test: the
        # `bae` scheme's of its UI tests.
        checked="$BUNDLE_NAME"
        if [[ -z "$checked" ]]; then
            checked="$scheme"
            [[ "$scheme" == bae ]] && checked=baeUITests
        fi
        if [[ -d "$bundle" ]]; then
            xcrun xcresulttool get test-results tests --path "$bundle" > "$RESULTS/tests.json"
            python3 scripts/xcresult-tests-ran.py "$RESULTS/tests.json" --bundle "$checked" "$@" ||
                status=1
        fi
    done
fi
exit "$status"
