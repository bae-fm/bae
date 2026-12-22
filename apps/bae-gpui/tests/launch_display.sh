#!/usr/bin/env bash
set -euo pipefail

binary=$1
case "${DISPLAY:+x11}${WAYLAND_DISPLAY:+wayland}" in
    x11) export BAE_SMOKE_BACKEND=x11; tools=(xdotool) ;;
    wayland) export BAE_SMOKE_BACKEND=wayland; tools=(swaymsg wtype jq) ;;
    *) echo "Set DISPLAY for X11 or WAYLAND_DISPLAY for Wayland." >&2; exit 2 ;;
esac
for tool in "${tools[@]}"; do
    if ! command -v "$tool" >/dev/null; then
        echo "The $BAE_SMOKE_BACKEND launch test requires $tool on PATH." >&2
        exit 127
    fi
done

private=$(mktemp -d "${TEST_TMPDIR:-/tmp}/bae-launch.XXXXXXXX")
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

"$binary" --exact native_app_child --ignored --nocapture >"$private/bae.log" 2>&1 &
app=$!
[[ $(timeout 20 head -n 1 "$BAE_SMOKE_READY") == ready ]]

case "$BAE_SMOKE_BACKEND" in
x11)
    id=$(timeout 6 xdotool search --sync --onlyvisible --pid "$app" --name '^bae$')
    timeout 5 xdotool windowactivate --sync "$id"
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
