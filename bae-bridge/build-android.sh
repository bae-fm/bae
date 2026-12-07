#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/build-layout.sh

# The Android builds go in target-android, the checkout's own folder for them
# (.build-dirs), where this script reads the libraries back from. The host
# tools it runs build in the host target.
ANDROID_TARGET_DIR="target-android"

usage() {
    echo "Usage: $0 [--release] [--abi <abi>]..."
    echo "  Builds bae-bridge for Android. Debug by default."
    echo "  Without --abi, builds every ABI in bae.abis (bae-android/gradle.properties),"
    echo "  as CI does. Local scripts pass one: run.sh the connected device's, the"
    echo "  others this machine's emulator's: --abi host names it (android_host_abi in"
    echo "  toolchain.sh)."
    echo ""
    echo "  BAE_BRIDGE_FEATURES selects the cargo feature set (default:"
    echo "  'oauth-providers,cast'), which picks the Gradle edition the bindings"
    echo "  feed: a set containing oauth-providers writes the 'full' edition's"
    echo "  bindings, anything else writes the 'baeium' (S3-only) edition's."
    echo "  Casting ships in every edition. For baeium:"
    echo "  BAE_BRIDGE_FEATURES=cast $0"
}

CARGO_PROFILE="debug"
CARGO_FLAGS=""
ABIS=()
while [[ $# -gt 0 ]]; do
    case "$1" in
        -h|--help) usage; exit 0;;
        --release) CARGO_PROFILE="release"; CARGO_FLAGS="--release"; shift;;
        --abi) ABIS+=("$2"); shift 2;;
        *) echo "Unknown argument: $1" >&2; usage >&2; exit 1;;
    esac
done

source bae-android/toolchain.sh
android_rust_env
OBJCOPY="$ANDROID_NDK_TOOLCHAIN/bin/llvm-objcopy"
STRIP="$ANDROID_NDK_TOOLCHAIN/bin/llvm-strip"
if [[ ${#ABIS[@]} -eq 0 ]]; then
    IFS=, read -ra ABIS <<<"$ANDROID_ABIS"
fi
for i in "${!ABIS[@]}"; do
    if [[ "${ABIS[$i]}" == host ]]; then
        ABIS[i]=$(android_host_abi)
    fi
done
for ABI in "${ABIS[@]}"; do
    if [[ ",$ANDROID_ABIS," != *",$ABI,"* ]]; then
        echo "build-android.sh: $ABI is not in bae.abis ($ANDROID_ABIS)" >&2
        exit 1
    fi
    rustup target add "$(android_rust_target "$ABI")"
done

# The bridge's cargo features, which pick the Gradle edition: oauth-providers
# is 'full', without it 'baeium'. `cast` ships in every edition.
BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES-oauth-providers,cast}"

# The edition's bindings dir, which its flavor's sourceSet reads.
case ",$BAE_BRIDGE_FEATURES," in
    *,oauth-providers,*) BINDINGS_DIR="bae-bridge/kotlin-bindings-full" ;;
    *) BINDINGS_DIR="bae-bridge/kotlin-bindings-baeium" ;;
esac

# The pinned release's FFmpeg and libvips for each arch, installed when
# missing.
./scripts/build-ffmpeg-android.sh
./scripts/build-libvips-android.sh

# Build each selected ABI.
for ABI in "${ABIS[@]}"; do
    TARGET=$(android_rust_target "$ABI")
    # The FFmpeg download names each arch by its target triple's first part.
    FA="${TARGET%%-*}"
    echo "Building bae-bridge for $ABI ($TARGET, $CARGO_PROFILE, features: ${BAE_BRIDGE_FEATURES:-(none)})..."
    FFMPEG_DIR="$ANDROID_FFMPEG_DIR/$FA" LIBVIPS_DIR="$ANDROID_LIBVIPS_DIR/$FA" ./scripts/cargo.sh build $CARGO_FLAGS "${ANDROID_CARGO_CONFIG[@]}" --target "$TARGET" --target-dir "$ANDROID_TARGET_DIR" -p bae-bridge --features "$BAE_BRIDGE_FEATURES"
done

# Bindings come from the built .a: the release .so is stripped of the uniffi
# metadata the generator reads.
FIRST_TARGET=$(android_rust_target "${ABIS[0]}")
echo "Generating Kotlin bindings into $BINDINGS_DIR ..."
# Regenerated from scratch so another feature set's functions can't linger.
rm -rf "$BINDINGS_DIR"
mkdir -p "$BINDINGS_DIR"
# The generator is its own host-only package so this build doesn't compile
# bae-library again.
./scripts/cargo.sh build -p bae-uniffi-bindgen
BINDGEN="target/debug/uniffi-bindgen"
"$BINDGEN" generate \
    --library "$ANDROID_TARGET_DIR/$FIRST_TARGET/$CARGO_PROFILE/libbae_bridge.a" \
    --language kotlin \
    --out-dir "$BINDINGS_DIR/" \
    --no-format
# The fields screen reads answer, from the library the bindings come from, which
# scripts/check-screen-fields.sh reads.
target/debug/screen-fields "$ANDROID_TARGET_DIR/$FIRST_TARGET/$CARGO_PROFILE/libbae_bridge.a" \
    >"$BINDINGS_DIR/screen-fields.json"

# loc-gen emits core_strings.xml per locale; the old set is deleted first so a
# dropped locale can't linger.
echo "Generating localization string resources (Android)..."
RES_DIR=bae-android/app/src/main/res
LOC_STAGING="$(mktemp -d)"
trap 'rm -rf "$LOC_STAGING"' EXIT
./scripts/cargo.sh run -q -p bae-loc --bin loc-gen -- emit --target android --out-dir "$LOC_STAGING"
find "$RES_DIR" -name core_strings.xml -delete
( cd "$LOC_STAGING" && find . -name core_strings.xml -print0 ) | while IFS= read -r -d '' rel; do
    dest="$RES_DIR/${rel#./}"
    mkdir -p "$(dirname "$dest")"
    cp "$LOC_STAGING/${rel#./}" "$dest"
done

echo "Generating the theme (Android)..."
./scripts/cargo.sh run -q -p bae-theme --bin theme-gen -- emit --target android --out-dir bae-android/app/generated/theme

# Every shipped ABI's dir is wiped so only the selected ABIs ship.
echo "Installing .so files (stripped; debug symbols split out)..."
JNILIBS=bae-android/app/src/main/jniLibs
for ABI in ${ANDROID_ABIS//,/ }; do
    rm -rf "${JNILIBS:?}/$ABI"
done
for ABI in "${ABIS[@]}"; do
    TARGET=$(android_rust_target "$ABI")
    FA="${TARGET%%-*}"
    DEST="$JNILIBS/$ABI"
    SYMDIR="bae-android/debug-symbols/$ABI"
    mkdir -p "$DEST" "$SYMDIR"
    SRC="$ANDROID_TARGET_DIR/$TARGET/$CARGO_PROFILE/libbae_bridge.so"
    # Ship a stripped .so and keep the debug info beside it for symbolicating
    # native crashes: ndk-stack --sym bae-android/debug-symbols/<abi> --dump <logcat>
    "$OBJCOPY" --only-keep-debug "$SRC" "$SYMDIR/libbae_bridge.so.debug"
    "$STRIP" --strip-all -o "$DEST/libbae_bridge.so" "$SRC"
    "$OBJCOPY" --add-gnu-debuglink="$SYMDIR/libbae_bridge.so.debug" "$DEST/libbae_bridge.so"
    # The FFmpeg libraries libbae_bridge.so links against ship beside it.
    for so in libavcodec libavformat libavutil libswresample; do
        cp "$ANDROID_FFMPEG_DIR/$FA/lib/$so.so" "$DEST/"
    done
    # So do libvips and every library of its dist, which it loads.
    cp "$ANDROID_LIBVIPS_DIR/$FA/lib/"*.so "$DEST/"
done

echo ""
echo "Done ($CARGO_PROFILE) for: ${ABIS[*]}"
echo "Outputs:"
for ABI in "${ABIS[@]}"; do
    echo "  $JNILIBS/$ABI/libbae_bridge.so (stripped)"
    echo "  bae-android/debug-symbols/$ABI/libbae_bridge.so.debug (symbols)"
done
echo "  $BINDINGS_DIR/"
