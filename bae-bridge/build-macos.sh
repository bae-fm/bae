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
    echo "  Builds the macOS arm64 slice of the BaeKit bridge XCFramework. Debug is the default."
    echo ""
    echo "  BAE_BRIDGE_FEATURES selects the cargo feature set (default:"
    echo "  'oauth-providers,cloudkit,cast'). For baeium, set BAE_BRIDGE_FEATURES=cast."
    echo "  The bridge includes dev-reset. Debug also includes test-keyring and test-hooks."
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

# The Mac slice of the Swift package's bridge is for development.
BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:-oauth-providers,cloudkit,cast}"
case ",$BAE_BRIDGE_FEATURES," in
    *,dev-reset,*) ;;
    *) BAE_BRIDGE_FEATURES="$BAE_BRIDGE_FEATURES,dev-reset" ;;
esac
# UI tests launch the debug app with an in-memory keychain, so they never touch
# the login keychain.
if [[ "$CARGO_PROFILE" == "debug" ]]; then
    for feature in test-keyring test-hooks; do
        case ",$BAE_BRIDGE_FEATURES," in
            *,"$feature",*) ;;
            *) BAE_BRIDGE_FEATURES="$BAE_BRIDGE_FEATURES,$feature" ;;
        esac
    done
fi
export BAE_BRIDGE_FEATURES

# Match the minimum macOS version of the Bazel-built Mac app.
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-15.0}"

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
INSTALLED_ALBUM_GRID_BINDINGS="apps/BaeKit/Sources/BaeBridge/bae_bridge_album_grid_macos.swift"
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
ALBUM_GRID_UNIFFI_CONFIG="bae-bridge/album-grid/uniffi.toml"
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
       [[ "$ALBUM_GRID_UNIFFI_CONFIG" -nt "$COMPLETION_STAMP" ]] ||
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
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_album_grid.swift" ]] ||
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
       [[ ! -f "$SWIFT_BINDINGS_DIR/bae_bridge_album_gridFFI.h" ]] ||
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
       [[ ! -f "$INSTALLED_ALBUM_GRID_BINDINGS" ]] ||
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
    trap 'rm -rf "$GENERATION_TMP"' EXIT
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
        "$GENERATED_BINDINGS/bae_bridge_album_gridFFI.h" \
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
