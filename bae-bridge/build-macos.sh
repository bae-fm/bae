#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."

# Every cargo build here goes in target-macos, the checkout's own folder for
# the macOS bridge, where this script reads the libraries back
# from. The host tools build there too: this script exports
# MACOSX_DEPLOYMENT_TARGET (below), which cc-built dependencies watch, so
# building them in the host target would rebuild what other builds compiled
# there.
MACOS_TARGET_DIR="target-macos"

RUST_HOST="$(rustc -vV | sed -n 's/^host: //p')"
MACOS_TARGET="aarch64-apple-darwin"

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    echo "Usage: $0 [--release]"
    echo "  Builds bae-bridge for macOS (arm64). Debug by default."
    echo ""
    echo "  BAE_BRIDGE_FEATURES selects the cargo feature set (default:"
    echo "  'oauth-providers,cloudkit,cast'). The Swift compilation"
    echo "  conditions are derived from the same set so the generated bindings"
    echo "  and the app's #if guards never disagree. For a baeium (S3-only)"
    echo "  build: BAE_BRIDGE_FEATURES=cast $0"
    echo ""
    echo "  A debug build adds 'test-keyring', the in-memory keychain UI tests"
    echo "  start the app with, and 'memory-storage', the in-memory storage a"
    echo "  hosted test's library keeps its storage in, and 'test-hooks', the"
    echo "  calls that tests make and no release exports."
    echo "  Every build adds 'dev-reset', the --dev-reset"
    echo "  launch argument, except the release the release workflow builds with"
    echo "  BAE_RELEASE_BUILD=1: that build is a release build, and every other"
    echo "  build is a dev build."
    exit 0
fi

CARGO_PROFILE="debug"
CARGO_FLAGS=""
if [[ "${1:-}" == "--release" ]]; then
    CARGO_PROFILE="release"
    CARGO_FLAGS="--release"
fi

if [[ "$RUST_HOST" == "$MACOS_TARGET" ]]; then
    CARGO_ARTIFACT_DIR="$MACOS_TARGET_DIR/$CARGO_PROFILE"
else
    CARGO_ARTIFACT_DIR="$MACOS_TARGET_DIR/$MACOS_TARGET/$CARGO_PROFILE"
fi

# FFMPEG_DIR defaults to .cargo/config.toml's bae-ffmpeg/dist.
./scripts/check-ffmpeg-dist.sh scripts/setup-ffmpeg.sh "${FFMPEG_DIR:-bae-ffmpeg/dist}"

# The bridge's cargo features, from which the Swift #if conditions are derived.
BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:-oauth-providers,cloudkit,cast}"
# A build is a dev build unless the release workflow sets BAE_RELEASE_BUILD=1,
# whatever its profile. A dev build has 'dev-reset', so a developer resets its
# library with --dev-reset, and the app compiled for it never updates itself.
# The release has neither.
case ",$BAE_BRIDGE_FEATURES," in
    *,dev-reset,*) HAS_DEV_RESET=1 ;;
    *) HAS_DEV_RESET=0 ;;
esac
if [[ "${BAE_RELEASE_BUILD:-}" == "1" ]]; then
    if [[ "$HAS_DEV_RESET" == 1 ]]; then
        echo "BAE_RELEASE_BUILD=1 builds a release build, which has no dev-reset feature" >&2
        exit 1
    fi
elif [[ "$HAS_DEV_RESET" == 0 ]]; then
    BAE_BRIDGE_FEATURES="$BAE_BRIDGE_FEATURES,dev-reset"
fi
# UI tests launch the debug app with an in-memory keychain, so they never touch
# the login keychain, and give a test's library storage kept in memory.
if [[ "$CARGO_PROFILE" == "debug" ]]; then
    for feature in test-keyring memory-storage test-hooks; do
        case ",$BAE_BRIDGE_FEATURES," in
            *,"$feature",*) ;;
            *) BAE_BRIDGE_FEATURES="$BAE_BRIDGE_FEATURES,$feature" ;;
        esac
    done
fi
export BAE_BRIDGE_FEATURES

# Each Rust feature's Swift compilation condition.
SWIFT_CONDITIONS=""
case ",$BAE_BRIDGE_FEATURES," in
    *,oauth-providers,*) SWIFT_CONDITIONS="$SWIFT_CONDITIONS BAE_OAUTH_PROVIDERS" ;;
esac
case ",$BAE_BRIDGE_FEATURES," in
    *,cloudkit,*) SWIFT_CONDITIONS="$SWIFT_CONDITIONS BAE_CLOUDKIT" ;;
esac
case ",$BAE_BRIDGE_FEATURES," in
    *,test-keyring,*) SWIFT_CONDITIONS="$SWIFT_CONDITIONS BAE_TEST_KEYRING" ;;
esac
case ",$BAE_BRIDGE_FEATURES," in
    *,dev-reset,*) SWIFT_CONDITIONS="$SWIFT_CONDITIONS BAE_DEV_RESET" ;;
esac
SWIFT_CONDITIONS="$(echo "$SWIFT_CONDITIONS" | xargs)"

# Without cloudkit the app signs with the baeium entitlements, which drop the
# iCloud keys that need a paid account to sign.
ENTITLEMENTS_OVERRIDE=""
case ",$BAE_BRIDGE_FEATURES," in
    *,cloudkit,*) ;;
    *) ENTITLEMENTS_OVERRIDE="CODE_SIGN_ENTITLEMENTS = bae/bae-baeium.entitlements" ;;
esac

# The staticlib links into the app, so build it for the app's deployment
# target. The scheme pre-action receives it from Xcode; a build from a terminal
# (CI) reads it from project.yml. cc-built dependencies
# (aws-lc-sys, libsqlite3-sys, ffmpeg-sys-next, objc2, ...) watch this variable,
# so without it the two kinds of build rebuilt them and everything above them
# each time they alternated.
if [ -z "${MACOSX_DEPLOYMENT_TARGET:-}" ]; then
    MACOSX_DEPLOYMENT_TARGET="$(sed -n 's/^ *macOS: "\(.*\)"$/\1/p' apps/bae-macos/bae/project.yml)"
    [ -n "$MACOSX_DEPLOYMENT_TARGET" ] || { echo "no macOS deploymentTarget in apps/bae-macos/bae/project.yml" >&2; exit 1; }
fi
export MACOSX_DEPLOYMENT_TARGET

# Use sccache if available, unless the caller already selected a wrapper.
if [ -z "${RUSTC_WRAPPER+x}" ] && command -v sccache &> /dev/null; then
    export RUSTC_WRAPPER=sccache
fi

echo "Building for macOS (arm64, $CARGO_PROFILE, features: $BAE_BRIDGE_FEATURES)..."
# The app links only the staticlib, so `cargo rustc --crate-type staticlib`
# builds only it: the crate also lists a cdylib for the other platforms, and
# compiling and linking it here costs time and feeds nothing. The bindings come
# from the staticlib's uniffi metadata.
if [[ "$RUST_HOST" == "$MACOS_TARGET" ]]; then
    ./scripts/cargo.sh rustc $CARGO_FLAGS --target-dir "$MACOS_TARGET_DIR" -p bae-bridge --lib \
        --features "$BAE_BRIDGE_FEATURES" --crate-type staticlib
else
    ./scripts/cargo.sh rustc $CARGO_FLAGS --target "$MACOS_TARGET" --target-dir "$MACOS_TARGET_DIR" \
        -p bae-bridge --lib --features "$BAE_BRIDGE_FEATURES" --crate-type staticlib
fi
./scripts/cargo.sh build $CARGO_FLAGS --target-dir "$MACOS_TARGET_DIR" -p bae-uniffi-bindgen

# The Swift compilation conditions for the feature set, which Signing.xcconfig
# includes.
FEATURES_XCCONFIG="apps/bae-macos/bae/Features.xcconfig"
echo "Writing Swift compilation conditions: ${SWIFT_CONDITIONS:-(none)}"
FEATURES_XCCONFIG_TMP="${FEATURES_XCCONFIG}.tmp.$$"
{
    echo "// Generated by bae-bridge/build-macos.sh from BAE_BRIDGE_FEATURES."
    echo "// Do not edit: it is overwritten on every bridge build and tracks the"
    echo "// cargo feature set the bridge was compiled with."
    echo "SWIFT_ACTIVE_COMPILATION_CONDITIONS = \$(inherited) $SWIFT_CONDITIONS"
    [ -n "$ENTITLEMENTS_OVERRIDE" ] && echo "$ENTITLEMENTS_OVERRIDE"
} > "$FEATURES_XCCONFIG_TMP"
if cmp -s "$FEATURES_XCCONFIG_TMP" "$FEATURES_XCCONFIG"; then
    rm "$FEATURES_XCCONFIG_TMP"
else
    mv "$FEATURES_XCCONFIG_TMP" "$FEATURES_XCCONFIG"
fi

SWIFT_BINDINGS_DIR="bae-bridge/swift-bindings-macos"
# The staticlib links into the app, and the generator reads its uniffi metadata.
STATIC_LIB="$CARGO_ARTIFACT_DIR/libbae_bridge.a"
BINDGEN="$MACOS_TARGET_DIR/$CARGO_PROFILE/uniffi-bindgen"
INSTALLED_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_macos.swift"
INSTALLED_SHARED_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_shared_macos.swift"
INSTALLED_EDITING_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_editing_macos.swift"
INSTALLED_IMPORT_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_import_macos.swift"
INSTALLED_PEOPLE_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_people_macos.swift"
INSTALLED_PLAYBACK_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_playback_macos.swift"
INSTALLED_PLAYLISTS_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_playlists_macos.swift"
INSTALLED_ALBUMS_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_albums_macos.swift"
INSTALLED_TRANSFERS_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_transfers_macos.swift"
INSTALLED_SEARCH_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_search_macos.swift"
INSTALLED_SETTINGS_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_settings_macos.swift"
INSTALLED_SYNC_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_sync_macos.swift"
# The module map that lists every component's header.
MODULE_MAP="bae-bridge/bae_bridgeFFI.modulemap"
XCFRAMEWORK="apps/BaeKit/Frameworks/BaeBridgeFFI.xcframework"
COMPLETION_STAMP="$SWIFT_BINDINGS_DIR/.generation-complete"
# The generator's settings, and the install step that rewrites what it
# generates: a change to either changes the bindings without changing the
# libraries.
UNIFFI_CONFIG="bae-bridge/uniffi.toml"
SHARED_UNIFFI_CONFIG="bae-bridge/shared/uniffi.toml"
EDITING_UNIFFI_CONFIG="bae-bridge/editing/uniffi.toml"
IMPORT_UNIFFI_CONFIG="bae-bridge/import/uniffi.toml"
PEOPLE_UNIFFI_CONFIG="bae-bridge/people/uniffi.toml"
PLAYBACK_UNIFFI_CONFIG="bae-bridge/playback/uniffi.toml"
PLAYLISTS_UNIFFI_CONFIG="bae-bridge/playlists/uniffi.toml"
ALBUMS_UNIFFI_CONFIG="bae-bridge/albums/uniffi.toml"
TRANSFERS_UNIFFI_CONFIG="bae-bridge/transfers/uniffi.toml"
SEARCH_UNIFFI_CONFIG="bae-bridge/search/uniffi.toml"
SETTINGS_UNIFFI_CONFIG="bae-bridge/settings/uniffi.toml"
SYNC_UNIFFI_CONFIG="bae-bridge/sync/uniffi.toml"
CANCELLABLE_GROUPS="bae-bridge/swift-cancellable.toml"
CANCELLABLE_TOOL="bae-bridge/swift-cancellable.py"
INSTALL_BINDINGS="bae-bridge/install-swift-bindings.sh"
XCFRAMEWORK_TOOL="bae-bridge/xcframework.py"
# The tools need tomllib (Python 3.11), and Xcode puts its own 3.9 python3 first
# on PATH. A failure prints which Pythons exist.
FIND_PYTHON="bae-bridge/find-python.sh"
PYTHON="$("./$FIND_PYTHON")"
EXPECTED_STAMP="$CARGO_PROFILE|$BAE_BRIDGE_FEATURES"
NEEDS_GENERATION=0

if [[ ! -f "$COMPLETION_STAMP" ]]; then
    NEEDS_GENERATION=1
else
    STAMP_CONTENT="$(cat "$COMPLETION_STAMP")"
    if [[ "$STAMP_CONTENT" != "$EXPECTED_STAMP" ]] ||
       [[ "$STATIC_LIB" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$SHARED_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$EDITING_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$IMPORT_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$PEOPLE_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$PLAYBACK_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$PLAYLISTS_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$ALBUMS_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$TRANSFERS_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$SEARCH_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$SETTINGS_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$SYNC_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$MODULE_MAP" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$CANCELLABLE_GROUPS" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$CANCELLABLE_TOOL" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$INSTALL_BINDINGS" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$XCFRAMEWORK_TOOL" -nt "$COMPLETION_STAMP" ]] ||
       [[ "$FIND_PYTHON" -nt "$COMPLETION_STAMP" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_shared.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_editing.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_import.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_people.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_playback.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_playlists.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_albums.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_transfers.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_search.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_settings.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_sync.swift" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridgeFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_sharedFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_editingFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_importFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_peopleFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_playbackFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_playlistsFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_albumsFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_transfersFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_searchFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_settingsFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_syncFFI.h" ]] ||
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridgeFFI.modulemap" ]] ||
       [[ ! -f "$INSTALLED_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_SHARED_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_EDITING_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_IMPORT_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_PEOPLE_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_PLAYBACK_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_PLAYLISTS_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_ALBUMS_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_TRANSFERS_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_SEARCH_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_SETTINGS_BINDINGS" ]] ||
       [[ ! -f "$INSTALLED_SYNC_BINDINGS" ]] ||
       ! "$PYTHON" "$XCFRAMEWORK_TOOL" has macos "$XCFRAMEWORK"; then
        NEEDS_GENERATION=1
    fi
fi

if [[ "$NEEDS_GENERATION" -eq 1 ]]; then
    echo "Generating Swift bindings and the XCFramework's macOS slice..."
    rm -f "$COMPLETION_STAMP"

    GENERATION_TMP="$(mktemp -d "$MACOS_TARGET_DIR/bridge-generation.XXXXXX")"
    trap 'rm -rf "$GENERATION_TMP" "$FEATURES_XCCONFIG_TMP"' EXIT
    GENERATED_BINDINGS="$GENERATION_TMP/swift-bindings"
    mkdir -p "$GENERATED_BINDINGS"
    CANCELLABLE_CONFIG="$GENERATION_TMP/swift-cancellable.toml"
    "$PYTHON" "$CANCELLABLE_TOOL" desktop "$BAE_BRIDGE_FEATURES" "$CANCELLABLE_CONFIG"

    # Without --no-format the generator runs `swift format <file>`, which
    # prints the formatted file to stdout and leaves the file on disk as it
    # was. The generator discards that output, so formatting changes nothing
    # and only costs time.
    "$BINDGEN" generate \
        --library "$STATIC_LIB" \
        --language swift \
        --config "$CANCELLABLE_CONFIG" \
        --out-dir "$GENERATED_BINDINGS/" \
        --no-format

    cp "$MODULE_MAP" "$GENERATED_BINDINGS/bae_bridgeFFI.modulemap"
    mkdir -p "$GENERATED_BINDINGS/headers"
    cp "$GENERATED_BINDINGS/bae_bridgeFFI.h" "$GENERATED_BINDINGS/bae_bridge_sharedFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_editingFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_importFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_peopleFFI.h" "$GENERATED_BINDINGS/bae_bridge_playlistsFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_playbackFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_searchFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_albumsFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_settingsFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_transfersFFI.h" \
        "$GENERATED_BINDINGS/bae_bridge_syncFFI.h" \
        "$GENERATED_BINDINGS/headers/"
    cp "$MODULE_MAP" "$GENERATED_BINDINGS/headers/module.modulemap"

    # Each generated file replaces its installed copy only when its bytes
    # differ, so a Rust change that keeps the bridge's exports leaves the
    # headers' modification times, which Xcode compiles Swift again for.
    mkdir -p "$SWIFT_BINDINGS_DIR/headers"
    ( cd "$GENERATED_BINDINGS" && find . -type f -print0 ) | while IFS= read -r -d '' relative; do
        if ! cmp -s "$GENERATED_BINDINGS/$relative" "$SWIFT_BINDINGS_DIR/$relative"; then
            mv "$GENERATED_BINDINGS/$relative" "$SWIFT_BINDINGS_DIR/$relative"
        fi
    done
    ./bae-bridge/install-swift-bindings.sh macos

    # The iOS slices build-ios.sh wrote stay in the xcframework.
    "$PYTHON" "$XCFRAMEWORK_TOOL" write macos "$XCFRAMEWORK" \
        -library "$STATIC_LIB" \
        -headers "$SWIFT_BINDINGS_DIR/headers"

    STAMP_TMP="$SWIFT_BINDINGS_DIR/.generation-complete.tmp.$$"
    printf '%s\n' "$EXPECTED_STAMP" > "$STAMP_TMP"
    mv "$STAMP_TMP" "$COMPLETION_STAMP"

    rm -rf "$GENERATION_TMP"
    trap - EXIT
fi

# The fields screen reads answer, from the library the bindings come from, which
# scripts/check-screen-fields.sh reads.
"$MACOS_TARGET_DIR/$CARGO_PROFILE/screen-fields" "$STATIC_LIB" >"$SWIFT_BINDINGS_DIR/screen-fields.json"

echo "Generating localization String Catalog (Apple)..."
./scripts/cargo.sh run -q $CARGO_FLAGS --target-dir "$MACOS_TARGET_DIR" -p bae-loc --bin loc-gen -- \
    emit --target apple --out-dir apps/BaeKit/Sources/BaeKit/Resources

echo "Generating the theme (Apple)..."
./scripts/cargo.sh run -q $CARGO_FLAGS --target-dir "$MACOS_TARGET_DIR" -p bae-theme --bin theme-gen -- \
    emit --target apple --out-dir apps/BaeKit/Sources/BaeKit/Generated

echo ""
echo "Done ($CARGO_PROFILE). Outputs:"
echo "  $XCFRAMEWORK/"
echo "  $INSTALLED_BINDINGS"
