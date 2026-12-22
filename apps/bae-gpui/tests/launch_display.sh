#!/usr/bin/env bash
set -euo pipefail

binary=$1
case "${DISPLAY:+x11}${WAYLAND_DISPLAY:+wayland}" in
    x11) export BAE_SMOKE_BACKEND=x11 ;;
    wayland) export BAE_SMOKE_BACKEND=wayland ;;
    *) echo "Set DISPLAY for X11 or WAYLAND_DISPLAY for Wayland." >&2; exit 2 ;;
esac

private=$(mktemp -d "$TEST_TMPDIR/bae-launch.XXXXXXXX")
app=
cleanup() {
    status=$?
    trap - EXIT
    if [[ $status != 0 ]]; then
        for log in "$private"/*.log; do
            if [[ -f "$log" ]]; then
                tail -n 40 "$log"
            fi
        done
    fi
    if [[ -n "$app" ]]; then
        kill "$app" 2>/dev/null || true
        wait "$app" 2>/dev/null || true
    fi
    rm -rf "$private"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 1' TERM INT
unset GPUI_HEADLESS WAYLAND_SOCKET
export BAE_SMOKE_HOME="$private/home"
export BAE_SMOKE_READY="$private/ready"
mkdir -m 700 "$BAE_SMOKE_HOME"
mkfifo "$BAE_SMOKE_READY"

# The child keeps a write end open so an early exit gives the reader EOF.
"$binary" --exact native_app_child --ignored --nocapture >"$private/bae.log" 2>&1 3>"$BAE_SMOKE_READY" &
app=$!
if ! read -r ready <"$BAE_SMOKE_READY" || [[ $ready != ready ]]; then
    echo "The app exited before it reported its first draw." >&2
    exit 1
fi

case "$BAE_SMOKE_BACKEND" in
x11)
    id=$(xdotool search --sync --onlyvisible --pid "$app" --name '^bae$')
    xdotool windowactivate --sync "$id"
    [[ $(xdotool getwindowfocus) == "$id" ]]
    xdotool key --clearmodifiers ctrl+w
    ;;
wayland)
    swaymsg "[pid=$app] focus"
    swaymsg --raw -t get_tree | jq -e --argjson pid "$app" \
        'recurse(.nodes[]?, .floating_nodes[]?) | select(.pid == $pid and .focused == true)' >/dev/null
    wtype -M ctrl w -m ctrl
    ;;
esac

wait "$app"
app=
