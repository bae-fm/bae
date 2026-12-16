#!/usr/bin/env bash
# Source this script for the iOS build paths and xcodebuild arguments.
# Run it with ios or ios-packages to print the corresponding path.

_xcode_ios_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../apps/bae-ios/bae" && pwd)"

# Each tree is named by its real path: <folder> (a `.build` the builds tool
# links to the build volume) resolved through its links, then <leaf>.
# xcodebuild resolves the links in a -derivedDataPath that exists and keeps one
# that doesn't yet as given, so a tree named by its linked path was recorded
# under one path by the build that created it and another by the next; every
# compile command names the tree, so that next build recompiled all of it (889
# Swift files for test.sh's tree). A folder that doesn't exist (CI, before the
# links) is named as given.
_xcode_trees_real() {
    local folder="$1" leaf="$2" real
    if real="$(cd "$folder" 2>/dev/null && pwd -P)"; then
        printf '%s/%s\n' "$real" "$leaf"
    else
        printf '%s/%s\n' "$folder" "$leaf"
    fi
}

XCODE_IOS_TREE="$(_xcode_trees_real "$_xcode_ios_root/.build" derivedData)"
XCODE_IOS_ARGS=(-derivedDataPath "$XCODE_IOS_TREE")

# Xcode uses the versions pinned in the iOS project's Package.resolved.
# builds shares the package checkout by lockfile hash on each Mac.
# GitHub and manual runs put it beside the iOS build tree.
if [[ -n "${BUILDS_SWIFT_PACKAGES:-}" ]]; then
    _xcode_packages_hash="$(shasum -a 256 "$_xcode_ios_root/Package.resolved")"
    XCODE_IOS_PACKAGES="$BUILDS_SWIFT_PACKAGES/${_xcode_packages_hash:0:16}"
else
    XCODE_IOS_PACKAGES="$(_xcode_trees_real "$_xcode_ios_root/.build" SourcePackages)"
fi
XCODE_PACKAGE_FLAGS=(-scmProvider system -disablePackageRepositoryCache -skipPackageUpdates -disableAutomaticPackageResolution)
XCODE_IOS_PACKAGES_ARGS=(-clonedSourcePackagesDirPath "$XCODE_IOS_PACKAGES" "${XCODE_PACKAGE_FLAGS[@]}")

# Resolves the packages of the project <project> into <folder>, one of the
# folders above, before a script's first xcodebuild that builds. Two
# resolutions into one empty folder at once fail ("Couldn't check out
# revision", on Xcode 27.2), so the resolution holds an exclusive lock on
# <folder>.lock. A resolution that finds the folder resolved unpacks nothing
# and writes only the folder's workspace-state.json, and so do the builds that
# follow it, which may run at the same time as other checkouts' builds.
xcode_resolve_packages() {
    local project="$1" folder="$2"
    mkdir -p "$(dirname "$folder")"
    lockf -k "$folder.lock" xcodebuild -resolvePackageDependencies -project "$project" \
        -clonedSourcePackagesDirPath "$folder" "${XCODE_PACKAGE_FLAGS[@]}"
}

# The iOS tree's products: the built apps and tests, and beside them the test
# plan (`.xctestrun`) that a build for testing writes for each scheme. A run
# without building reads only this folder, so the builds tool can copy it to
# another Mac and run the tests there (`.app-build`'s `built ios` line).
XCODE_IOS_PRODUCTS="$XCODE_IOS_TREE/Build/Products"

# Prints the path of the test plan that a build for testing of the iOS scheme
# <scheme> wrote for this Mac's simulator SDK, or with `mac` second for the
# iPhone app on this Mac (the device SDK's), and fails, saying so, when the
# products folder has none.
xcode_ios_test_plan() {
    local platform=iphonesimulator sdk plan
    [[ "${2:-}" == mac ]] && platform=iphoneos
    sdk="$(xcrun --sdk "$platform" --show-sdk-version)" || return 1
    plan="$XCODE_IOS_PRODUCTS/$1_$platform$sdk-arm64.xctestrun"
    if [[ ! -f "$plan" ]]; then
        echo "$plan is missing: build the tests first with apps/bae-ios/test.sh --build-only" >&2
        return 1
    fi
    printf '%s\n' "$plan"
}

# The cores xcodebuild may use: the cores the builds tool reserved for the step
# (BUILDS_CORES). Unset, as when the person runs a script by hand, the array is
# empty and xcodebuild uses every core. Expand it as
# ${XCODE_JOBS_ARGS[@]+"${XCODE_JOBS_ARGS[@]}"}, which an empty array needs
# under `set -u` in bash 3.2.
XCODE_JOBS_ARGS=()
if [[ -n "${BUILDS_CORES:-}" ]]; then
    XCODE_JOBS_ARGS=(-jobs "$BUILDS_CORES")
fi

# Xcode omits the index store by default for generic destinations.
XCODE_INDEXED_ARGS=(COMPILER_INDEX_STORE_ENABLE=YES)
XCODE_IOS_INDEX="$XCODE_IOS_TREE/Index.noindex/DataStore"

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    case "${1:-}" in
        ios-packages) printf '%s\n' "$XCODE_IOS_PACKAGES" ;;
        ios) printf '%s\n' "$XCODE_IOS_TREE" ;;
        *)
            echo "Usage: $0 ios|ios-packages" >&2
            exit 1
            ;;
    esac
fi
