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
# A status of 0 alone does not say that the recipe made its dist: on Windows on
# ARM a run of it has ended early and given 0.
status=0
bash scripts/build-libvips.sh "windows-$cpu" "$work/dist" || status=$?
release="$(cat scripts/bae-libvips-release)"
if [[ ! -f "$work/dist/VERSION" || "$(cat "$work/dist/VERSION")" != "$release" ]]; then
    echo "$0: scripts/build-libvips.sh ended with status $status and left no dist of $release" >&2
    exit $((status == 0 ? 1 : status))
fi
if [[ "$status" != 0 ]]; then exit "$status"; fi
# VERSION is copied last, so an output that has it is whole.
# windows_libvips.cmd looks for it, in case this bash ends early too.
mv "$work/dist/VERSION" "$work/VERSION"
mkdir -p "$out"
cp -R "$work/dist/." "$out/"
cp "$work/VERSION" "$out/VERSION"
