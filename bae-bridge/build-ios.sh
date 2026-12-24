#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."

# Every cargo build here goes in target-ios, the checkout's own folder for the
# iOS bridge, where this script reads the libraries back from.
# The host tools build there too: bae-bridge/ios-host-cargo.sh sets the macOS
# SDK and deployment target, which cc-built dependencies watch, so building
# them in the host target would rebuild what other builds compiled there.
IOS_TARGET_DIR="target-ios"

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    echo "Usage: $0 [--release] [--simulator-only]"
    echo "  Builds bae-bridge for iOS (device + simulator). Debug by default."
    echo "  --simulator-only builds only the simulator slice, which the tests and"
    echo "  the shots run on, and writes an xcframework with that slice alone."
    echo ""
    echo "  BAE_BRIDGE_FEATURES selects the cargo feature set (default:"
    echo "  'oauth-providers,cloudkit,cast'; iOS builds no desktop code). The Swift"
    echo "  compilation conditions are derived from the same set so the generated"
    echo "  bindings and the app's #if guards never disagree. For a baeium"
    echo "  (S3-only) build: BAE_BRIDGE_FEATURES=cast $0"
    echo "  BAE_IOS_MULTICAST=YES (default NO) adds the 'multicast' feature and signs"
    echo "  with the multicast entitlement; NO finds receivers through Bonjour."
    echo "  A debug build adds 'test-keyring', the in-memory keychain UI tests"
    echo "  start the app with."
    exit 0
fi

CARGO_PROFILE="debug"
CARGO_FLAGS=""
SIMULATOR_ONLY=NO
for argument in "$@"; do
    case "$argument" in
        --release)
            CARGO_PROFILE="release"
            CARGO_FLAGS="--release"
            ;;
        --simulator-only) SIMULATOR_ONLY=YES ;;
        *)
            echo "Unknown argument '$argument'" >&2
            exit 1
            ;;
    esac
done

# The bridge's cargo features, from which the Swift #if conditions are derived.
# Only an unset variable takes the default; the baeium build is `cast`.
BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES-oauth-providers,cloudkit,cast}"
# UI tests launch the debug app with an in-memory keychain, so they never touch
# the simulator's keychain; a release build has none.
if [[ "$CARGO_PROFILE" == "debug" ]]; then
    case ",$BAE_BRIDGE_FEATURES," in
        *,test-keyring,*) ;;
        *) BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:+$BAE_BRIDGE_FEATURES,}test-keyring" ;;
    esac
    case ",$BAE_BRIDGE_FEATURES," in
        *,test-hooks,*) ;;
        *) BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:+$BAE_BRIDGE_FEATURES,}test-hooks" ;;
    esac
fi
# BAE_IOS_MULTICAST (apps/bae-ios/bae/Config.xcconfig) YES finds receivers with bae's
# own multicast discovery and UPnP, and signs with the multicast entitlement;
# NO uses the system's Bonjour service.
BAE_IOS_MULTICAST="${BAE_IOS_MULTICAST:-NO}"
case "$BAE_IOS_MULTICAST" in
    YES)
        case ",$BAE_BRIDGE_FEATURES," in
            *,multicast,*) ;;
            *) BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:+$BAE_BRIDGE_FEATURES,}multicast" ;;
        esac
        ;;
    NO) ;;
    *)
        echo "BAE_IOS_MULTICAST is '$BAE_IOS_MULTICAST', which is neither YES nor NO" >&2
        exit 1
        ;;
esac
export BAE_BRIDGE_FEATURES

# The Swift compilation conditions the app reads: the edition, which the
# oauth-providers feature marks, and the in-memory keychain of a debug build.
SWIFT_CONDITIONS=""
case ",$BAE_BRIDGE_FEATURES," in
    *,oauth-providers,*) SWIFT_CONDITIONS="$SWIFT_CONDITIONS BAE_OAUTH_PROVIDERS" ;;
esac
case ",$BAE_BRIDGE_FEATURES," in
    *,test-keyring,*) SWIFT_CONDITIONS="$SWIFT_CONDITIONS BAE_TEST_KEYRING" ;;
esac
SWIFT_CONDITIONS="$(echo "$SWIFT_CONDITIONS" | xargs)"

# Without cloudkit the app signs with the baeium entitlements, which drop the
# iCloud keys so a free provisioning profile can sign it. With multicast it signs
# with the file that adds the multicast entitlement.
ENTITLEMENTS_FILE=""
case ",$BAE_BRIDGE_FEATURES," in
    *,cloudkit,*) [ "$BAE_IOS_MULTICAST" = YES ] && ENTITLEMENTS_FILE="bae-multicast.entitlements" ;;
    *)
        ENTITLEMENTS_FILE="bae-baeium.entitlements"
        [ "$BAE_IOS_MULTICAST" = YES ] && ENTITLEMENTS_FILE="bae-baeium-multicast.entitlements"
        ;;
esac
ENTITLEMENTS_OVERRIDE=""
[ -n "$ENTITLEMENTS_FILE" ] && ENTITLEMENTS_OVERRIDE="CODE_SIGN_ENTITLEMENTS = bae/$ENTITLEMENTS_FILE"

if command -v sccache &> /dev/null; then
    export RUSTC_WRAPPER=sccache
fi

rustup target add aarch64-apple-ios aarch64-apple-ios-sim 2>/dev/null || true

# At least the prebuilt FFmpeg libs' minimum (16.0), or the link needs runtime
# symbols the SDK lacks.
IOS_DEPLOYMENT_TARGET=16.0

# ffmpeg-sys-next finds FFmpeg through FFMPEG_DIR and then does not pass the
# target to bindgen, so these per-arch clang args are what keep its struct
# layouts from being the host's. scripts/build-ffmpeg-ios.sh installs the
# pinned release's static libs when they are missing.
FFMPEG_DEVICE="$(pwd)/bae-ffmpeg/ios/aarch64-apple-ios"
FFMPEG_SIM="$(pwd)/bae-ffmpeg/ios/aarch64-apple-ios-sim"
./scripts/build-ffmpeg-ios.sh

DEVICE_SDK="$(xcrun --sdk iphoneos --show-sdk-path)"
SIM_SDK="$(xcrun --sdk iphonesimulator --show-sdk-path)"

# FFmpeg needs zlib, which a cdylib's link has to name. The app links only the
# staticlib, and `cargo rustc --crate-type staticlib` builds only it: the crate
# also lists a cdylib for the other platforms, which costs a link here and
# feeds nothing.
IOS_RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-lz"

if [[ "$SIMULATOR_ONLY" == NO ]]; then
    echo "Building for iOS device (arm64, $CARGO_PROFILE, features: $BAE_BRIDGE_FEATURES)..."
    FFMPEG_DIR="$FFMPEG_DEVICE" \
    IPHONEOS_DEPLOYMENT_TARGET="$IOS_DEPLOYMENT_TARGET" \
    RUSTFLAGS="$IOS_RUSTFLAGS" \
    BINDGEN_EXTRA_CLANG_ARGS="--target=arm64-apple-ios16.0 -isysroot $DEVICE_SDK -I$FFMPEG_DEVICE/include" \
    ./scripts/cargo.sh rustc $CARGO_FLAGS --target aarch64-apple-ios --target-dir "$IOS_TARGET_DIR" -p bae-bridge --lib --features "$BAE_BRIDGE_FEATURES" --crate-type staticlib
fi

echo "Building for iOS simulator (arm64, $CARGO_PROFILE, features: $BAE_BRIDGE_FEATURES)..."
FFMPEG_DIR="$FFMPEG_SIM" \
IPHONEOS_DEPLOYMENT_TARGET="$IOS_DEPLOYMENT_TARGET" \
RUSTFLAGS="$IOS_RUSTFLAGS" \
SDKROOT="$SIM_SDK" \
BINDGEN_EXTRA_CLANG_ARGS="--sysroot=$SIM_SDK -target arm64-apple-ios16.0-simulator -I$FFMPEG_SIM/include" \
./scripts/cargo.sh rustc $CARGO_FLAGS --target aarch64-apple-ios-sim --target-dir "$IOS_TARGET_DIR" -p bae-bridge --lib --features "$BAE_BRIDGE_FEATURES" --crate-type staticlib

# The Swift compilation conditions for the feature set, which project.yml
# includes.
FEATURES_XCCONFIG="apps/bae-ios/bae/Features.xcconfig"
echo "Writing Swift compilation conditions: ${SWIFT_CONDITIONS:-(none)}"
FEATURES_XCCONFIG_TMP="${FEATURES_XCCONFIG}.tmp.$$"
trap 'rm -f "$FEATURES_XCCONFIG_TMP"' EXIT
{
    echo "// Generated by bae-bridge/build-ios.sh from BAE_BRIDGE_FEATURES."
    echo "// Do not edit: it is overwritten on every bridge build and tracks the"
    echo "// cargo feature set the bridge was compiled with."
    echo "SWIFT_ACTIVE_COMPILATION_CONDITIONS = \$(inherited) $SWIFT_CONDITIONS"
    # The project's build step reads this line to rebuild the bridge when
    # BAE_IOS_MULTICAST changes.
    echo "BAE_BRIDGE_MULTICAST = $BAE_IOS_MULTICAST"
    [ -n "$ENTITLEMENTS_OVERRIDE" ] && echo "$ENTITLEMENTS_OVERRIDE"
} > "$FEATURES_XCCONFIG_TMP"
# Written only when its bytes differ: a changed modification time makes Xcode
# configure and compile the app again.
if cmp -s "$FEATURES_XCCONFIG_TMP" "$FEATURES_XCCONFIG"; then
    rm "$FEATURES_XCCONFIG_TMP"
else
    mv "$FEATURES_XCCONFIG_TMP" "$FEATURES_XCCONFIG"
fi

echo "Generating Swift bindings..."
SWIFT_BINDINGS_DIR="bae-bridge/swift-bindings-ios"
# Written last, once the xcframework holds this build's iOS slices: the app's
# pre-build step rebuilds the bridge when an input is newer than it.
COMPLETION_STAMP="$SWIFT_BINDINGS_DIR/.generation-complete"
mkdir -p "$SWIFT_BINDINGS_DIR"
rm -f "$COMPLETION_STAMP"
# The generator is its own host-only package so this build doesn't compile
# bae-app-base again.
./bae-bridge/ios-host-cargo.sh build --target-dir "$IOS_TARGET_DIR" -p bae-uniffi-bindgen
BINDGEN="$IOS_TARGET_DIR/debug/uniffi-bindgen"
CANCELLABLE_CONFIG="$IOS_TARGET_DIR/swift-cancellable.toml"
python3 bae-bridge/swift-cancellable.py mobile "$BAE_BRIDGE_FEATURES" "$CANCELLABLE_CONFIG"
# Without --no-format the generator runs `swift format <file>`, which prints
# the formatted file to stdout and leaves the file on disk as it was. The
# generator discards that output, so formatting changes nothing and only costs
# time.
# Both slices compile the same Rust, so either library gives the same bindings.
BINDGEN_SLICE="aarch64-apple-ios"
[[ "$SIMULATOR_ONLY" == YES ]] && BINDGEN_SLICE="aarch64-apple-ios-sim"
"$BINDGEN" generate \
    --library "$IOS_TARGET_DIR/$BINDGEN_SLICE/$CARGO_PROFILE/libbae_bridge.a" \
    --language swift \
    --config "$CANCELLABLE_CONFIG" \
    --out-dir "$SWIFT_BINDINGS_DIR/" \
    --no-format
# The module map that lists every component's header.
cp bae-bridge/bae_bridgeFFI.modulemap "$SWIFT_BINDINGS_DIR/bae_bridgeFFI.modulemap"
# The fields screen reads answer, from the library the bindings come from, which
# scripts/check-screen-fields.sh reads.
"$IOS_TARGET_DIR/debug/screen-fields" "$IOS_TARGET_DIR/$BINDGEN_SLICE/$CARGO_PROFILE/libbae_bridge.a" \
    >"$SWIFT_BINDINGS_DIR/screen-fields.json"

echo "Generating localization String Catalog (Apple)..."
./bae-bridge/ios-host-cargo.sh run -q --target-dir "$IOS_TARGET_DIR" -p bae-loc --bin loc-gen -- emit --target apple --out-dir apps/BaeKit/Sources/BaeKit/Resources

echo "Generating the theme (Apple)..."
./bae-bridge/ios-host-cargo.sh run -q --target-dir "$IOS_TARGET_DIR" -p bae-theme --bin theme-gen -- emit --target apple --out-dir apps/BaeKit/Sources/BaeKit/Generated

# The iOS app compiles against bindings matching the iOS xcframework, installed
# as their own os(iOS)-gated file.
./bae-bridge/install-swift-bindings.sh ios

# A Rust staticlib doesn't carry its C dependencies, so the FFmpeg libs are
# merged in and the app links only the xcframework. libswscale is not linked.
# A merged library is merged again only when one of its inputs is newer than
# the last merge, and replaces the old one only when its bytes differ: each is
# about 1.8 GB, and the xcframework below is written again when a merged
# library is newer than it. The last merge's time is the time of "$merged.merged".
merge_slice() {
    local merged="$1" ffmpeg="$2" bridge="$3" input
    local inputs=("$bridge" "$ffmpeg/lib/libavcodec.a" "$ffmpeg/lib/libavformat.a" \
        "$ffmpeg/lib/libavutil.a" "$ffmpeg/lib/libswresample.a")
    if [[ -f "$merged" && -f "$merged.merged" ]]; then
        local fresh=YES
        for input in "${inputs[@]}"; do
            [[ "$input" -nt "$merged.merged" ]] && fresh=NO
        done
        if [[ "$fresh" == YES ]]; then
            return
        fi
    fi
    echo "Merging FFmpeg static libs into $merged..."
    rm -f "$merged.merged"
    libtool -static -o "$merged.tmp" "${inputs[@]}"
    if cmp -s "$merged.tmp" "$merged"; then
        rm "$merged.tmp"
    else
        mv "$merged.tmp" "$merged"
    fi
    touch "$merged.merged"
}
SIM_MERGED="$IOS_TARGET_DIR/aarch64-apple-ios-sim/$CARGO_PROFILE/libbae_bridge_merged.a"
merge_slice "$SIM_MERGED" "$FFMPEG_SIM" "$IOS_TARGET_DIR/aarch64-apple-ios-sim/$CARGO_PROFILE/libbae_bridge.a"
SLICE_ARGUMENTS=()
if [[ "$SIMULATOR_ONLY" == NO ]]; then
    DEVICE_MERGED="$IOS_TARGET_DIR/aarch64-apple-ios/$CARGO_PROFILE/libbae_bridge_merged.a"
    merge_slice "$DEVICE_MERGED" "$FFMPEG_DEVICE" "$IOS_TARGET_DIR/aarch64-apple-ios/$CARGO_PROFILE/libbae_bridge.a"
    SLICE_ARGUMENTS=(-library "$DEVICE_MERGED" -headers "$SWIFT_BINDINGS_DIR/headers")
fi
SLICE_ARGUMENTS+=(-library "$SIM_MERGED" -headers "$SWIFT_BINDINGS_DIR/headers")

# The headers are copied only when their content changed, so the xcframework's
# own freshness check below sees an unchanged build as unchanged.
mkdir -p "$SWIFT_BINDINGS_DIR/headers"
for header in bae_bridgeFFI.h bae_bridge_sharedFFI.h bae_bridge_editingFFI.h bae_bridge_importFFI.h bae_bridge_peopleFFI.h \
    bae_bridge_playbackFFI.h bae_bridge_playlistsFFI.h bae_bridge_searchFFI.h bae_bridge_album_gridFFI.h bae_bridge_albumsFFI.h \
    bae_bridge_settingsFFI.h bae_bridge_transfersFFI.h bae_bridge_syncFFI.h; do
    cmp -s "$SWIFT_BINDINGS_DIR/$header" "$SWIFT_BINDINGS_DIR/headers/$header" ||
        cp "$SWIFT_BINDINGS_DIR/$header" "$SWIFT_BINDINGS_DIR/headers/"
done
cmp -s "$SWIFT_BINDINGS_DIR/bae_bridgeFFI.modulemap" "$SWIFT_BINDINGS_DIR/headers/module.modulemap" ||
    cp "$SWIFT_BINDINGS_DIR/bae_bridgeFFI.modulemap" "$SWIFT_BINDINGS_DIR/headers/module.modulemap"

# The macOS slice build-macos.sh wrote stays in the xcframework. It is written
# again only when it lacks a slice of this build, or a library or header is
# newer than the last write: it is about 3.3 GB. A write replaces only the
# files whose bytes differ, so the last write's time is the time of
# "$XCFRAMEWORK_STAMP", not of the xcframework's files.
XCFRAMEWORK="apps/BaeKit/Frameworks/BaeBridgeFFI.xcframework"
XCFRAMEWORK_STAMP="$SWIFT_BINDINGS_DIR/.xcframework-written"
XCFRAMEWORK_SLICES=(--simulator)
[[ "$SIMULATOR_ONLY" == NO ]] && XCFRAMEWORK_SLICES=(--device --simulator)
XCFRAMEWORK_FRESH=YES
[[ -f "$XCFRAMEWORK_STAMP" ]] || XCFRAMEWORK_FRESH=NO
python3 bae-bridge/xcframework.py has ios "$XCFRAMEWORK" "${XCFRAMEWORK_SLICES[@]}" || XCFRAMEWORK_FRESH=NO
if [[ "$XCFRAMEWORK_FRESH" == YES ]]; then
    for input in "$SIM_MERGED" ${DEVICE_MERGED:+"$DEVICE_MERGED"} "$SWIFT_BINDINGS_DIR"/headers/*; do
        [[ "$input" -nt "$XCFRAMEWORK_STAMP" ]] && XCFRAMEWORK_FRESH=NO
    done
fi
if [[ "$XCFRAMEWORK_FRESH" == NO ]]; then
    echo "Writing the XCFramework's iOS slices..."
    rm -f "$XCFRAMEWORK_STAMP"
    python3 bae-bridge/xcframework.py write ios "$XCFRAMEWORK" "${SLICE_ARGUMENTS[@]}"
    touch "$XCFRAMEWORK_STAMP"
fi
touch "$COMPLETION_STAMP"

echo ""
echo "Done ($CARGO_PROFILE). Outputs:"
echo "  apps/BaeKit/Frameworks/BaeBridgeFFI.xcframework/ (its iOS slices)"
echo "  apps/BaeKit/Sources/BaeBridge/bae_bridge_ios.swift"
