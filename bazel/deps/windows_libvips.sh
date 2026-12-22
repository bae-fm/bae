#!/usr/bin/env bash
# The Windows recipe shares the system Universal CRT across GLib and libvips.
# Work outside the execroot to keep the paths inside GLib short.
set -euo pipefail
cpu="$1"
downloads="$PWD/$2"
out="$PWD/$3"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
export XDG_CACHE_HOME="$work"
# Meson asks Python for the Windows home during CMake dependency lookup.
# Keep that lookup inside the action's temporary directory.
USERPROFILE="$(cygpath -w "$work")"
export USERPROFILE
export PATH="$(cygpath -u "$pythonLocation"):$PATH"
export http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9
mkdir -p "$work/bae-libvips-build"
cp -RL "$downloads" "$work/bae-libvips-build/downloads"
chmod -R u+w "$work/bae-libvips-build"
bash scripts/build-libvips.sh "windows-$cpu" "$work/dist"
mkdir -p "$out"
cp -R "$work/dist/." "$out/"
