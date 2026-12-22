#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."

# The Android builds go in target-android, the checkout's own folder for them,
# where this script reads the libraries back from. The host tools it runs
# build in the host target.
ANDROID_TARGET_DIR="target-android"

usage() {
    echo "Usage: $0 [--release] [--abi <abi>]..."
    echo "  Builds bae-bridge for Android. Debug by default."
    echo "  Without --abi, builds every ABI in bae.abis (apps/bae-android/gradle.properties),"
    echo "  as CI does. Local scripts pass this machine's emulator's: --abi host names"
    echo "  it (android_host_abi in toolchain.sh)."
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

source apps/bae-android/toolchain.sh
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

BAE_BRIDGE_FEATURES=$(android_bridge_features)
# A debug build has the calls that Android's tests make; a release has none.
if [[ "$CARGO_PROFILE" == "debug" ]]; then
    case ",$BAE_BRIDGE_FEATURES," in
        *,test-hooks,*) ;;
        *) BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:+$BAE_BRIDGE_FEATURES,}test-hooks" ;;
    esac
fi
BINDINGS_DIR=$(android_bindings_dir "$BAE_BRIDGE_FEATURES")

# The pinned release's FFmpeg and libvips for each arch, installed when
# missing.
./scripts/build-ffmpeg-android.sh
./scripts/build-libvips-android.sh

# Replaces the file at "$2" with the one at "$1" only when the bytes differ, so
# an output that a build leaves the same keeps its modification time.
copy_if_changed() {
    mkdir -p "$(dirname "$2")"
    cmp -s "$1" "$2" || cp "$1" "$2"
}

# The app ships only the cdylib, and `cargo rustc --crate-type cdylib` builds
# only it: the crate also lists a staticlib for Apple, which costs a compile
# and 2 GB here and feeds nothing. A release profile strips the cdylib of the
# uniffi metadata the generator reads, and jniLibs below gets a stripped copy
# anyway, so a release build keeps the symbols in the library that the
# generator reads.
BRIDGE_CARGO_CONFIG=("${ANDROID_CARGO_CONFIG[@]}")
[[ "$CARGO_PROFILE" == release ]] && BRIDGE_CARGO_CONFIG+=(--config profile.release.strip=false)

# Build each selected ABI.
for ABI in "${ABIS[@]}"; do
    TARGET=$(android_rust_target "$ABI")
    # The FFmpeg download names each arch by its target triple's first part.
    FA="${TARGET%%-*}"
    echo "Building bae-bridge for $ABI ($TARGET, $CARGO_PROFILE, features: ${BAE_BRIDGE_FEATURES:-(none)})..."
    FFMPEG_DIR="$ANDROID_FFMPEG_DIR/$FA" LIBVIPS_DIR="$ANDROID_LIBVIPS_DIR/$FA" ./scripts/cargo.sh rustc $CARGO_FLAGS "${BRIDGE_CARGO_CONFIG[@]}" --target "$TARGET" --target-dir "$ANDROID_TARGET_DIR" -p bae-bridge --lib --features "$BAE_BRIDGE_FEATURES" --crate-type cdylib
done

# Bindings come from the built .so.
FIRST_TARGET=$(android_rust_target "${ABIS[0]}")
echo "Generating Kotlin bindings into $BINDINGS_DIR ..."
# Generated into a folder of their own, then each file replaces its installed
# copy only when its bytes differ, and a file the generator no longer writes is
# removed, so another feature set's functions can't linger.
GENERATED_BINDINGS="$(mktemp -d)"
LOC_STAGING="$(mktemp -d)"
trap 'rm -rf "$GENERATED_BINDINGS" "$LOC_STAGING"' EXIT
mkdir -p "$BINDINGS_DIR"
# The generator is its own host-only package so this build doesn't compile
# bae-app-base again.
./scripts/cargo.sh build -p bae-uniffi-bindgen
BINDGEN="target/debug/uniffi-bindgen"
"$BINDGEN" generate \
    --library "$ANDROID_TARGET_DIR/$FIRST_TARGET/$CARGO_PROFILE/libbae_bridge.so" \
    --language kotlin \
    --out-dir "$GENERATED_BINDINGS/" \
    --no-format
while IFS= read -r -d '' installed; do
    [[ -e "$GENERATED_BINDINGS/${installed#"$BINDINGS_DIR"/}" || "$installed" == "$BINDINGS_DIR/screen-fields.json" ]] || rm "$installed"
done < <(find "$BINDINGS_DIR" -type f -print0)
while IFS= read -r -d '' generated; do
    copy_if_changed "$generated" "$BINDINGS_DIR/${generated#"$GENERATED_BINDINGS"/}"
done < <(find "$GENERATED_BINDINGS" -type f -print0)
# The fields screen reads answer, from the library the bindings come from, which
# scripts/check-screen-fields.sh reads.
target/debug/screen-fields "$ANDROID_TARGET_DIR/$FIRST_TARGET/$CARGO_PROFILE/libbae_bridge.so" \
    >"$BINDINGS_DIR/screen-fields.json"

# loc-gen emits core_strings.xml per locale. A locale it no longer emits is
# deleted, so a dropped locale can't linger, and each file replaces its
# installed copy only when its bytes differ.
echo "Generating localization string resources (Android)..."
RES_DIR=apps/bae-android/app/src/main/res
./scripts/cargo.sh run -q -p bae-loc --bin loc-gen -- emit --target android --out-dir "$LOC_STAGING"
while IFS= read -r -d '' installed; do
    [[ -e "$LOC_STAGING/${installed#"$RES_DIR"/}" ]] || rm "$installed"
done < <(find "$RES_DIR" -name core_strings.xml -print0)
while IFS= read -r -d '' generated; do
    copy_if_changed "$generated" "$RES_DIR/${generated#"$LOC_STAGING"/}"
done < <(find "$LOC_STAGING" -name core_strings.xml -print0)

echo "Generating the theme (Android)..."
./scripts/cargo.sh run -q -p bae-theme --bin theme-gen -- emit --target android --out-dir apps/bae-android/app/generated/theme

# A shipped ABI that is not selected is removed, so only the selected ABIs
# ship. Each selected ABI's folder is built in a staging folder, and each of its
# files replaces the installed one only when its bytes differ.
echo "Installing .so files (stripped)..."
JNILIBS=apps/bae-android/app/src/main/jniLibs
INSTALL_STAGING="$(mktemp -d)"
trap 'rm -rf "$GENERATED_BINDINGS" "$LOC_STAGING" "$INSTALL_STAGING"' EXIT
for ABI in ${ANDROID_ABIS//,/ }; do
    [[ " ${ABIS[*]} " == *" $ABI "* ]] || rm -rf "${JNILIBS:?}/$ABI"
done
for ABI in "${ABIS[@]}"; do
    TARGET=$(android_rust_target "$ABI")
    FA="${TARGET%%-*}"
    DEST="$INSTALL_STAGING/jniLibs/$ABI"
    SYMDIR="$INSTALL_STAGING/debug-symbols/$ABI"
    mkdir -p "$DEST" "$SYMDIR"
    SRC="$ANDROID_TARGET_DIR/$TARGET/$CARGO_PROFILE/libbae_bridge.so"
    "$STRIP" --strip-all -o "$DEST/libbae_bridge.so" "$SRC"
    # A release uploads its symbols to the crash reporter
    # (.github/workflows/android-build.yml), so it keeps them in a file beside
    # the stripped .so. A debug build writes no such file: ndk-stack --sym reads
    # the unstripped library's folder in $ANDROID_TARGET_DIR.
    if [[ "$CARGO_PROFILE" == release ]]; then
        "$OBJCOPY" --only-keep-debug "$SRC" "$SYMDIR/libbae_bridge.so.debug"
        "$OBJCOPY" --add-gnu-debuglink="$SYMDIR/libbae_bridge.so.debug" "$DEST/libbae_bridge.so"
    fi
    # The FFmpeg libraries libbae_bridge.so links against ship beside it.
    for so in libavcodec libavformat libavutil libswresample; do
        cp "$ANDROID_FFMPEG_DIR/$FA/lib/$so.so" "$DEST/"
    done
    # So do libvips and every library of its dist, which it loads.
    cp "$ANDROID_LIBVIPS_DIR/$FA/lib/"*.so "$DEST/"
    for pair in "$DEST:$JNILIBS/$ABI" "$SYMDIR:apps/bae-android/debug-symbols/$ABI"; do
        staged="${pair%%:*}"
        installed="${pair#*:}"
        mkdir -p "$installed"
        while IFS= read -r -d '' file; do
            [[ -e "$staged/${file#"$installed"/}" ]] || rm "$file"
        done < <(find "$installed" -type f -print0)
        while IFS= read -r -d '' file; do
            copy_if_changed "$file" "$installed/${file#"$staged"/}"
        done < <(find "$staged" -type f -print0)
    done
done

echo ""
echo "Done ($CARGO_PROFILE) for: ${ABIS[*]}"
echo "Outputs:"
for ABI in "${ABIS[@]}"; do
    echo "  $JNILIBS/$ABI/libbae_bridge.so (stripped)"
    if [[ "$CARGO_PROFILE" == release ]]; then
        echo "  apps/bae-android/debug-symbols/$ABI/libbae_bridge.so.debug (symbols)"
    fi
done
echo "  $BINDINGS_DIR/"
