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
printf 'The launch runner is waiting for the empty library to show.\n' >&2
"$binary" --exact native_app_child --ignored --nocapture >"$private/bae.log" 2>&1 3>"$BAE_SMOKE_READY" &
app=$!
exec {app_signals}<"$BAE_SMOKE_READY"

# Reads the app's next report, which must be `$1`. Sets `rest` to what follows it.
expect_report() {
    local report
    if ! read -r report rest <&"$app_signals" || [[ $report != "$1" ]]; then
        printf 'The app exited before it reported %s.\n' "$1" >&2
        exit 1
    fi
    printf 'The app reported %s.\n' "$1" >&2
}

# The empty library shows. The report says where the Import tab is in the window.
expect_report library
read -r tab_x tab_y <<<"$rest"

case "$BAE_SMOKE_BACKEND" in
x11)
    id=$(xdotool search --sync --onlyvisible --pid "$app" --name '^bae$')
    xdotool windowactivate --sync "$id"
    [[ $(xdotool getwindowfocus) == "$id" ]]
    xdotool mousemove --sync --window "$id" "$tab_x" "$tab_y" click 1
    expect_report import
    xdotool key --clearmodifiers slash
    xdotool type --clearmodifiers Album
    expect_report search
    xdotool key --clearmodifiers ctrl+q
    ;;
wayland)
    swaymsg "[pid=$app] focus"
    swaymsg --raw -t get_tree | jq -e --argjson pid "$app" \
        'recurse(.nodes[]?, .floating_nodes[]?) | select(.pid == $pid and .focused == true)' >/dev/null
    # Sway can focus the window before GPUI has bound a keyboard. This virtual
    # keyboard stays for the whole launch, so the app keeps the one it binds.
    mkfifo "$private/keyboard"
    wtype - <"$private/keyboard" &
    keyboard=$!
    exec {keyboard_input}>"$private/keyboard"
    expect_report focused
    # The headless compositor has a keyboard and no pointer, so the Import
    # section's key stands for a press on its tab.
    wtype -M ctrl -k 2 -m ctrl
    expect_report import
    wtype -k slash
    wtype Album
    expect_report search
    wtype -M ctrl -P q -p q -m ctrl
    ;;
esac
exec {app_signals}<&-

printf 'The launch runner sent Ctrl+Q and is waiting for the app to exit.\n' >&2
wait "$app"
app=
printf 'The app exited.\n' >&2
