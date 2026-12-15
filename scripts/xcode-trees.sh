#!/usr/bin/env bash
# The one definition of where the apps' Xcode builds go. Source it for the
# paths and the xcodebuild arguments that name them; run it with a tree's name
# (`scripts/xcode-trees.sh macos-run`) to print a tree's path. No other file
# passes -derivedDataPath (scripts/check-xcode-trees.py).
#
# The macOS app has three trees because its kinds of build differ in what they
# produce, not only in where:
#   macos-run       apps/bae-macos/run.sh: signed with the person's identity and
#                   provisioning, bundle id fm.bae.desktop, a plist that makes
#                   the app a Dock app. Holds the app the person launches, and
#                   what apps/bae-avalonia/run.sh and `builds build-app` read from
#                   it.
#   macos-unsigned  every other build of the app except the shot scenes':
#                   apps/bae-macos/test.sh's baeTests and baeUITests, and CI and the
#                   release workflow's builds. CODE_SIGNING_ALLOWED=NO, bundle
#                   id fm.bae.desktop.xcode (project.yml's Debug default), a
#                   plist generated as an agent app. A test or a check build
#                   would otherwise replace run.sh's bundle with an unsigned
#                   one.
#   macos-shots     the baeShots scheme, built the same way as macos-unsigned:
#                   apps/bae-macos/test.sh's baeShots build and run.
#                   Xcode puts a hosted test bundle in its host app's PlugIns,
#                   and a Swift Testing exit test in baeTests relaunches the
#                   app, which loads the newest bundle there. With baeShots in
#                   its own copy of bae.app, the unsigned tree's app holds
#                   baeTests alone.
# Each app's Swift packages go in one folder of their own, outside its trees,
# which every xcodebuild of the app names (the packages section below).
#
# The builds tool ages each tree on its own (an Xcode tree nothing built into
# for three days is deleted), so a tree added here is aged with no other edit.

_xcode_trees_repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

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

# BAE_MACOS_RUN_TREE is overridden by apps/bae-macos/tests/run-isolation.sh, which
# runs run.sh against a stub xcodebuild and must not touch the real tree.
XCODE_MACOS_RUN_TREE="${BAE_MACOS_RUN_TREE:-$(_xcode_trees_real "$_xcode_trees_repo/apps/bae-macos/bae/.build" runApp)}"
XCODE_MACOS_UNSIGNED_TREE="$(_xcode_trees_real "$_xcode_trees_repo/apps/bae-macos/bae/.build" unsigned)"
XCODE_MACOS_SHOTS_TREE="$(_xcode_trees_real "$_xcode_trees_repo/apps/bae-macos/bae/.build" shots)"
XCODE_IOS_TREE="$(_xcode_trees_real "$_xcode_trees_repo/apps/bae-ios/bae/.build" derivedData)"

XCODE_MACOS_RUN_ARGS=(-derivedDataPath "$XCODE_MACOS_RUN_TREE")
XCODE_MACOS_UNSIGNED_ARGS=(-derivedDataPath "$XCODE_MACOS_UNSIGNED_TREE")
XCODE_MACOS_SHOTS_ARGS=(-derivedDataPath "$XCODE_MACOS_SHOTS_TREE")
XCODE_IOS_ARGS=(-derivedDataPath "$XCODE_IOS_TREE")

# The Swift packages. Each app resolves the versions that the Package.resolved
# beside its project.yml pins (project.yml's postGenCommand copies it into the
# generated project), into a packages folder that every xcodebuild of the app
# names with the same flags, so no build resolves other versions or fetches
# updates. A tree that resolved into a folder of its own would unpack its own
# copy of Sentry's binary frameworks, 2.9 GB.
#
# In a step of the builds tool, BUILDS_SWIFT_PACKAGES names the Mac's shared
# packages folder, and the app's folder is the one in it named for its lock
# file's hash: every checkout on the Mac whose lock file has the same bytes
# resolves into it, so unzip writes Sentry's frameworks once per Mac and lock
# file instead of once per tree. Elsewhere (CI, a run by hand) the folder is the
# checkout's own, beside the app's trees.
_xcode_packages() {
    local app="$1" hash
    if [[ -n "${BUILDS_SWIFT_PACKAGES:-}" ]]; then
        hash="$(shasum -a 256 "$_xcode_trees_repo/$app/bae/Package.resolved")" || return 1
        printf '%s/%s\n' "$BUILDS_SWIFT_PACKAGES" "${hash:0:16}"
    else
        _xcode_trees_real "$_xcode_trees_repo/$app/bae/.build" SourcePackages
    fi
}
XCODE_MACOS_PACKAGES="$(_xcode_packages apps/bae-macos)"
XCODE_IOS_PACKAGES="$(_xcode_packages apps/bae-ios)"
XCODE_PACKAGE_FLAGS=(-scmProvider system -disablePackageRepositoryCache -skipPackageUpdates -disableAutomaticPackageResolution)
XCODE_MACOS_PACKAGES_ARGS=(-clonedSourcePackagesDirPath "$XCODE_MACOS_PACKAGES" "${XCODE_PACKAGE_FLAGS[@]}")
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

# The macOS run and shots trees that builds builds write no index: nothing reads
# it there, and it takes 43 to 107 MB a tree. Expand it like XCODE_JOBS_ARGS.
XCODE_INDEX_ARGS=()
if [[ -n "${BUILDS_CORES:-}" ]]; then
    XCODE_INDEX_ARGS=(COMPILER_INDEX_STORE_ENABLE=NO)
fi

# The macOS unsigned tree and the iOS tree write the index that CI's periphery
# and environment audit read. Xcode's default leaves it out of a build for a
# generic destination. A compile that Xcode's compilation cache answers writes
# no index, so only a build with that cache off, as CI's are, has a whole one;
# nothing reads the index of a build on the builds tool's Macs.
XCODE_INDEXED_ARGS=(COMPILER_INDEX_STORE_ENABLE=YES)

# Where the build index of each tree lives, for periphery and the environment
# audit.
XCODE_MACOS_UNSIGNED_INDEX="$XCODE_MACOS_UNSIGNED_TREE/Index.noindex/DataStore"
XCODE_IOS_INDEX="$XCODE_IOS_TREE/Index.noindex/DataStore"

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    case "${1:-}" in
        macos-run) printf '%s\n' "$XCODE_MACOS_RUN_TREE" ;;
        macos-unsigned) printf '%s\n' "$XCODE_MACOS_UNSIGNED_TREE" ;;
        macos-packages) printf '%s\n' "$XCODE_MACOS_PACKAGES" ;;
        ios-packages) printf '%s\n' "$XCODE_IOS_PACKAGES" ;;
        ios) printf '%s\n' "$XCODE_IOS_TREE" ;;
        *)
            echo "usage: $0 macos-run|macos-unsigned|macos-packages|ios|ios-packages" >&2
            exit 1
            ;;
    esac
fi
