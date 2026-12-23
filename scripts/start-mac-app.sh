#!/usr/bin/env bash
# Start a release of the Mac app from its disk image, wait for its window, save a
# picture of the screen and quit the app. Fails when the app exits or shows no
# window within a minute.
# Usage: start-mac-app.sh DMG PICTURE
set -euo pipefail

dmg=$1
picture=$2
work=$(mktemp -d)
trap 'hdiutil detach -quiet "$work/image" || true; rm -rf "$work"' EXIT

hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/image" "$dmg"
app=$(echo "$work/image"/*.app)
name=$(basename "$app" .app)
cp -R "$app" "$work/"
codesign --verify --deep --strict "$work/$name.app"
program="$work/$name.app/Contents/MacOS/$name"
file "$program"
"$program" &
pid=$!

# How many windows the process shows. The window server answers with no
# permission, which System Events needs.
cat > "$work/windows.swift" <<'SWIFT'
import CoreGraphics
import Foundation

let pid = Int(CommandLine.arguments[1])
guard let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] else {
    fatalError("the window server gave no list of windows")
}
print(windows.count { $0[kCGWindowOwnerPID as String] as? Int == pid && $0[kCGWindowLayer as String] as? Int == 0 })
SWIFT
swiftc -o "$work/windows" "$work/windows.swift"

shown=0
for ((second = 0; second < 60; second++)); do
    if ! kill -0 "$pid" 2>/dev/null; then
        wait "$pid" && status=0 || status=$?
        echo "$name exited with status $status before it showed a window" >&2
        exit 1
    fi
    shown=$("$work/windows" "$pid")
    if [[ "$shown" -gt 0 ]]; then break; fi
    sleep 1
done
# The window appears before its first frame.
sleep 3
screencapture -x "$picture"
if [[ "$shown" -eq 0 ]]; then
    kill "$pid"
    echo "$name showed no window in a minute" >&2
    exit 1
fi
kill -0 "$pid"
kill "$pid"
wait "$pid" || true
echo "$name opened its window"
