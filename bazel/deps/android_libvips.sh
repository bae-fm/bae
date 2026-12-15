#!/usr/bin/env bash
# Build libvips and the libraries it loads for one Android ABI with
# scripts/build-libvips.sh (bazel/deps/android_dists.bzl).
# Usage: android_libvips.sh HOST_CC NDK_MAKE PYTHON DOWNLOADS ABI DIST
source "$(dirname "$0")/android_env.sh"

downloads="$execroot/$4"
abi="$5"
out="$execroot/$6"

# The script finds the NDK in an Android SDK folder, under the version that
# apps/bae-android/gradle.properties pins.
ndk_version="$(sed -n 's/^bae\.ndkVersion=//p' "$execroot/apps/bae-android/gradle.properties")"
mkdir -p "$work/sdk/ndk"
ln -s "$ndk" "$work/sdk/ndk/$ndk_version"
export ANDROID_HOME="$work/sdk"
# toolchain.sh looks for a JDK, which this build doesn't use.
export JAVA_HOME="$work/no-jdk"

# Its downloads, already in its cache.
export XDG_CACHE_HOME="$work/cache"
mkdir -p "$XDG_CACHE_HOME/bae-libvips-build"
cp -RL "$downloads" "$XDG_CACHE_HOME/bae-libvips-build/downloads"
chmod -R u+w "$XDG_CACHE_HOME"

# The programs that the build runs where it builds: pkgconf, and the
# generators of the libraries' own builds.
llvm="$(cd "$ndk"/toolchains/llvm/prebuilt/*/bin && pwd)"
export CC="$host_cc" CC_FOR_BUILD="$host_cc"
export AR="$llvm/llvm-ar" AR_FOR_BUILD="$llvm/llvm-ar"
export RANLIB="$llvm/llvm-ranlib" NM="$llvm/llvm-nm"
# libjpeg-turbo assembles its x86_64 code with the NDK's yasm.
ln -s "$llvm/yasm" "$work/bin/yasm"
# pkgconf's configure looks for a linker, which the Linux workers lack.
if ! command -v ld > /dev/null; then
    ln -s "$llvm/ld.lld" "$work/bin/ld"
fi

"$execroot/scripts/build-libvips.sh" "android-$abi" "$work/dist"
cp -R "$work/dist/." "$out/"
