#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."

usage() {
    echo "Usage: $0 [--release]"
    echo "  Builds bae-bridge for this machine as the phones' build (the bae_phone"
    echo "  cfg, bae-desktop-cfg), with the Android build's features"
    echo "  (BAE_BRIDGE_FEATURES, as build-android.sh reads it), into the folder"
    echo "  bae.hostBridgeTargetDir names (apps/bae-android/gradle.properties). The"
    echo "  Android app's unit tests load it to drive the app over the real core."
    echo ""
    echo "  Then generates its Kotlin bindings and fails when they differ from the"
    echo "  ones build-android.sh wrote for the same features and profile, which the"
    echo "  app compiles against: the host library must export exactly what the"
    echo "  Android library exports. Run build-android.sh first."
}

CARGO_PROFILE="debug"
CARGO_FLAGS=()
while [[ $# -gt 0 ]]; do
    case "$1" in
        -h|--help) usage; exit 0;;
        --release) CARGO_PROFILE="release"; CARGO_FLAGS=(--release); shift;;
        *) echo "Unknown argument: $1" >&2; usage >&2; exit 1;;
    esac
done

source apps/bae-android/toolchain.sh
BAE_BRIDGE_FEATURES=$(android_bridge_features)
BINDINGS_DIR=$(android_bindings_dir "$BAE_BRIDGE_FEATURES")
if [[ ! -d "$BINDINGS_DIR" ]]; then
    echo "build-android-host.sh: $BINDINGS_DIR is missing; run bae-bridge/build-android.sh first" >&2
    exit 1
fi

# FFMPEG_DIR and LIBVIPS_DIR default to the host dists (.cargo/config.toml).
# The cfg goes in the rustflags, where both the manifests' cfg(..) tables and
# the build scripts read it; the build folder is its own, since the cfg
# rebuilds every crate.
echo "Building bae-bridge for the host's tests ($CARGO_PROFILE, features: ${BAE_BRIDGE_FEATURES:-(none)})..."
# memory-storage, which exports nothing here, keeps every library's storage in
# memory.
./scripts/cargo.sh build ${CARGO_FLAGS[@]+"${CARGO_FLAGS[@]}"} \
    --config 'build.rustflags=["--cfg","bae_phone"]' \
    --target-dir "$ANDROID_HOST_BRIDGE_TARGET_DIR" \
    -p bae-bridge --features "${BAE_BRIDGE_FEATURES:+$BAE_BRIDGE_FEATURES,}memory-storage,test-hooks"

case "$(uname -s)" in
    Darwin) LIBRARY="libbae_bridge.dylib" ;;
    *) LIBRARY="libbae_bridge.so" ;;
esac
LIBRARY_PATH="$ANDROID_HOST_BRIDGE_TARGET_DIR/$CARGO_PROFILE/$LIBRARY"

echo "Comparing its Kotlin bindings with $BINDINGS_DIR ..."
GENERATED="$(mktemp -d)"
trap 'rm -rf "$GENERATED"' EXIT
./scripts/cargo.sh build -p bae-uniffi-bindgen
target/debug/uniffi-bindgen generate \
    --library "$LIBRARY_PATH" \
    --language kotlin \
    --out-dir "$GENERATED/" \
    --no-format
# build-android.sh writes screen-fields.json beside the bindings.
if ! diff -r --exclude=screen-fields.json "$BINDINGS_DIR" "$GENERATED" >"$GENERATED.diff"; then
    echo "build-android-host.sh: the host library's exports differ from the Android library's:" >&2
    head -n 200 "$GENERATED.diff" >&2
    rm -f "$GENERATED.diff"
    exit 1
fi
rm -f "$GENERATED.diff"

echo ""
echo "Done ($CARGO_PROFILE): $LIBRARY_PATH"
