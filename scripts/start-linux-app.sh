#!/usr/bin/env bash
# Start a release of the Linux app on a display of its own, wait for its window,
# save a picture of the display and close the app. Fails when the app exits or
# shows no window within a minute. The app keeps its secrets in a new keyring in
# a home folder of its own, which the script deletes.
# Usage: start-linux-app.sh PROGRAM PICTURE
set -euo pipefail

if [[ "${1:-}" != --inside ]]; then
    exec xvfb-run --auto-servernum --server-args='-screen 0 1280x800x24' \
        dbus-run-session -- "$0" --inside "$@"
fi
shift

program=$1
picture=$2
name=$(basename "$program")
home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
mkdir -m 700 "$home/runtime"
# The app takes X11 when no Wayland display is named. The runner has no GPU, so
# Mesa draws on the CPU.
unset WAYLAND_DISPLAY
export HOME="$home" XDG_RUNTIME_DIR="$home/runtime"
# The password of the new keyring is empty.
echo | gnome-keyring-daemon --daemonize --unlock --components=secrets
"$program" &
app=$!

for ((second = 0; second < 60; second++)); do
    if ! kill -0 "$app" 2>/dev/null; then
        wait "$app" && status=0 || status=$?
        echo "$name exited with status $status before it showed a window" >&2
        exit 1
    fi
    # Both editions title the window bae, and its class starts with this id.
    if xwininfo -root -tree | grep -F '("fm.bae.desktop' >/dev/null; then
        window=1
        break
    fi
    sleep 1
done
xwininfo -root -tree
# The window appears before its first frame.
sleep 3
import -window root "$picture"
if [[ -z "${window:-}" ]]; then
    echo "$name showed no window in a minute" >&2
    exit 1
fi
kill -0 "$app"
kill "$app"
wait "$app" || true
echo "$name opened its window"
