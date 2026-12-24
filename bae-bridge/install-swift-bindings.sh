#!/bin/bash
set -euo pipefail

# Install one platform's generated uniffi bindings into the BaeBridge target,
# one file for each component of the bridge's library.
#
# The bindings are per-platform flavors: the macOS build exports the desktop
# bridge functions the iOS build omits. Each flavor is written to its own
# os()-gated file (bae_bridge_<flavor>.swift wrapped in #if os(macOS)/os(iOS)),
# so one worktree can hold both at once and each platform build compiles only
# its own. Compiling for a platform whose flavor file is absent fails at build
# with missing generated types — the same failure mode as a missing-bindings
# build, and only the flows that never built that platform's bridge hit it.
#
# Usage: install-swift-bindings.sh <macos|ios> [<bindings> <installed>]
# With no paths, the script installs the checkout's generated bindings
# (bae-bridge/swift-bindings-<flavor>/<component>.swift) into BaeKit. Bazel's
# build (bazel/macos, bazel/ios) names both paths of one component's file.

FLAVOR="${1:-}"
case "$FLAVOR" in
    macos) OS_COND="os(macOS)" ;;
    ios) OS_COND="os(iOS)" ;;
    *)
        echo "Usage: $0 <macos|ios> [<bindings> <installed>]" >&2
        exit 1
        ;;
esac

if [ $# -eq 1 ]; then
    cd "$(dirname "$0")/.."
    for component in bae_bridge bae_bridge_shared bae_bridge_editing bae_bridge_import bae_bridge_people bae_bridge_playback \
        bae_bridge_playlists bae_bridge_search bae_bridge_album_grid bae_bridge_albums bae_bridge_settings bae_bridge_transfers bae_bridge_sync; do
        "bae-bridge/install-swift-bindings.sh" "$FLAVOR" \
            "bae-bridge/swift-bindings-$FLAVOR/$component.swift" \
            "apps/BaeKit/Sources/BaeBridge/${component}_$FLAVOR.swift"
    done
    exit 0
elif [ $# -eq 3 ]; then
    SRC="$2"
    DEST="$3"
else
    echo "Usage: $0 <macos|ios> [<bindings> <installed>]" >&2
    exit 1
fi

if [ ! -f "$SRC" ]; then
    echo "Bindings not found: $SRC (run bae-bridge/build-$FLAVOR.sh first)" >&2
    exit 1
fi

mkdir -p "$(dirname "$DEST")"
TMP="${DEST}.tmp.$$"
trap 'rm -f "$TMP"' EXIT

# A test fake or a preview builds an object with `init(noHandle:)`, whose
# handle is 0. uniffi's clone reads a Rust object at that handle when a
# method the fake doesn't override reaches core, and segfaults inside Rust,
# leaving a crash report that reads as an app crash. Each object's
# `uniffiCloneHandle` stops first instead, naming the class and the method
# that reached it (`#function` as a default argument is the caller's). The
# count check fails the install when uniffi's template no longer has the
# line this rewrites.
CLONES=$(grep -c '^    public func uniffiCloneHandle() -> UInt64 {$' "$SRC" || true)
HANDLELESS=$(grep -c '^    public init(noHandle: NoHandle) {$' "$SRC" || true)
# A component with no object on this platform has none of the three lines.
OBJECTS=$(grep -c '^open class ' "$SRC" || true)
if [ "$CLONES" -ne "$OBJECTS" ] || [ "$HANDLELESS" -ne "$OBJECTS" ]; then
    echo "install-swift-bindings.sh: expected one uniffiCloneHandle and one init(noHandle:) per object in $SRC, found $CLONES and $HANDLELESS for $OBJECTS objects" >&2
    exit 1
fi

# The generated bindings file ends without a trailing newline, so emit an
# explicit blank line before #endif — otherwise it lands inside the final `//`
# comment and never closes the #if.
{
    echo "#if $OS_COND"
    sed 's/^    public func uniffiCloneHandle() -> UInt64 {$/    public func uniffiCloneHandle(_ caller: StaticString = #function) -> UInt64 {\
        precondition(handle != 0, "a handle-less \\(type(of: self)) reached core from \\(caller), which it does not override")/' "$SRC"
    echo ""
    echo "#endif"
} > "$TMP"

# Xcode compiles the BaeBridge module again whenever this file's modification
# time changes, so the script replaces the file only when its content differs.
# A run whose bindings match the installed ones leaves the file untouched.
if cmp -s "$TMP" "$DEST"; then
    rm "$TMP"
else
    mv "$TMP" "$DEST"
fi
trap - EXIT
