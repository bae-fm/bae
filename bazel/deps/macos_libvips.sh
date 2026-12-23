#!/usr/bin/env bash
# Build libvips and the libraries it loads for Intel Macs with
# scripts/build-libvips.sh (bazel/deps/macos_dists.bzl).
# Usage: macos_libvips.sh PYTHON DOWNLOADS DIST
set -euo pipefail

execroot="$PWD"
python="$execroot/$1"
downloads="$execroot/$2"
out="$execroot/$3"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bin" "$work/home"
export HOME="$work/home"
printf '#!/bin/sh\nexec "%s" "$@"\n' "$python" > "$work/bin/python3"
# macOS's make reads no job server that a worker names in MAKEFLAGS.
printf '#!/bin/sh\nunset MAKEFLAGS\nexec /usr/bin/make "$@"\n' > "$work/bin/make"
chmod 755 "$work/bin/python3" "$work/bin/make"
export PATH="$work/bin:$PATH"

# Every download is an input. A script that asks for one anyway fails here,
# through a proxy that refuses, instead of fetching it.
export http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9

# The script's downloads, already in its cache.
export XDG_CACHE_HOME="$work/cache"
mkdir -p "$XDG_CACHE_HOME/bae-libvips-build"
cp -RL "$downloads" "$XDG_CACHE_HOME/bae-libvips-build/downloads"
chmod -R u+w "$XDG_CACHE_HOME"

"$execroot/scripts/build-libvips.sh" macos-x86_64 "$work/dist"
cp -R "$work/dist/." "$out/"
