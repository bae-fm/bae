#!/usr/bin/env bash
# Build FFmpeg for both Android ABIs with bae-ffmpeg's build-android.sh
# (bazel/deps/android_dists.bzl).
# Usage: android_ffmpeg.sh HOST_CC NDK_MAKE PYTHON TARBALL AARCH64 X86_64
source "$(dirname "$0")/android_env.sh"

tarball="$execroot/$4"
sources="$(dirname "$tarball")"
version="${tarball##*/ffmpeg-}"
version="${version%.tar.xz}"

# configure compiles its host programs with gcc, and the script counts the
# cores with macOS's sysctl.
printf '#!/bin/sh\nexec "%s" "$@"\n' "$host_cc" > "$work/bin/gcc"
printf '#!/bin/sh\nexec python3 -c "import os; print(os.cpu_count())"\n' > "$work/bin/sysctl"
chmod 755 "$work/bin/gcc" "$work/bin/sysctl"

# The script unpacks its tarball into build/ unless it is there already.
mkdir -p "$work/script" "$work/build"
cp "$sources/build-android.sh" "$sources/verify-dist.sh" "$work/script/"
chmod 755 "$work/script/"*.sh
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' \
    "$tarball" "$work/build"

(cd "$work" && FFMPEG_VERSION="$version" ANDROID_NDK_HOME="$ndk" "$work/script/build-android.sh")

tar xzf "$work/dist/ffmpeg-android-aarch64.tar.gz" -C "$execroot/$5"
tar xzf "$work/dist/ffmpeg-android-x86_64.tar.gz" -C "$execroot/$6"
