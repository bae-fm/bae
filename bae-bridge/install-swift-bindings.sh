#!/bin/bash
set -euo pipefail

# Install one component's generated uniffi bindings: each object's handle gets
# a check before a call reaches core with it.
#
# Usage: install-swift-bindings.sh <bindings> <installed>
# Bazel's build (bazel/macos, bazel/ios) runs it for each component's file.

if [ $# -ne 2 ]; then
    echo "Usage: $0 <bindings> <installed>" >&2
    exit 1
fi
SRC="$1"
DEST="$2"

if [ ! -f "$SRC" ]; then
    echo "Bindings not found: $SRC" >&2
    exit 1
fi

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

mkdir -p "$(dirname "$DEST")"
sed 's/^    public func uniffiCloneHandle() -> UInt64 {$/    public func uniffiCloneHandle(_ caller: StaticString = #function) -> UInt64 {\
        precondition(handle != 0, "a handle-less \\(type(of: self)) reached core from \\(caller), which it does not override")/' "$SRC" > "$DEST"
