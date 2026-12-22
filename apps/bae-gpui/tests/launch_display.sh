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
keyboard=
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
    if [[ -n "$keyboard" ]]; then
        kill "$keyboard" 2>/dev/null || true
        wait "$keyboard" 2>/dev/null || true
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
printf 'The launch runner is waiting for the app to report its first draw.\n' >&2
"$binary" --exact native_app_child --ignored --nocapture >"$private/bae.log" 2>&1 3>"$BAE_SMOKE_READY" &
app=$!
exec {app_signals}<"$BAE_SMOKE_READY"
if ! read -r ready <&"$app_signals" || [[ $ready != ready ]]; then
    echo "The app exited before it reported its first draw." >&2
    exit 1
fi

printf 'The app reported its first draw. The launch runner is requesting window focus.\n' >&2
case "$BAE_SMOKE_BACKEND" in
x11)
    id=$(xdotool search --sync --onlyvisible --pid "$app" --name '^bae$')
    xdotool windowactivate --sync "$id"
    [[ $(xdotool getwindowfocus) == "$id" ]]
    printf 'The launch runner confirmed X11 window focus and is sending Ctrl+W.\n' >&2
    xdotool key --clearmodifiers ctrl+w
    ;;
wayland)
    swaymsg "[pid=$app] focus"
    swaymsg --raw -t get_tree | jq -e --argjson pid "$app" \
        'recurse(.nodes[]?, .floating_nodes[]?) | select(.pid == $pid and .focused == true)' >/dev/null
    printf 'Sway focused the window. The launch runner is waiting for the app to receive keyboard focus.\n' >&2
    # Sway can focus the window before GPUI has bound a keyboard. wtype creates
    # the virtual keyboard before reading stdin and sends the shortcut at EOF.
    mkfifo "$private/keyboard"
    wtype - -M ctrl -P w -p w -m ctrl <"$private/keyboard" &
    keyboard=$!
    exec {keyboard_input}>"$private/keyboard"
    if ! read -r focused <&"$app_signals" || [[ $focused != focused ]]; then
        printf 'The app exited before it reported Wayland keyboard focus.\n' >&2
        exit 1
    fi
    printf 'The app received Wayland keyboard focus. The launch runner is sending Ctrl+W.\n' >&2
    exec {keyboard_input}>&-
    wait "$keyboard"
    keyboard=
    ;;
esac
exec {app_signals}<&-

printf 'The launch runner sent Ctrl+W and is waiting for the app to exit.\n' >&2
wait "$app"
app=
printf 'The app exited.\n' >&2
