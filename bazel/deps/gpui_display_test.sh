#!/bin/bash
set -euo pipefail

wait_for_line() {
    local expected=$1 line
    while IFS= read -r line; do
        if [[ $line == $expected ]]; then
            return
        fi
    done
    printf 'The display client exited before it reported %s.\n' "$expected" >&2
    return 1
}

if [[ $1 == --client ]]; then
    display=$2
    # The client replaces the launcher. Read its children from the host's procfs.
    while read -r field launcher_pid rest; do
        [[ $field != Pid: ]] || break
    done </proc/self/status
    read -r children <"/proc/$launcher_pid/task/$launcher_pid/children" || true
    printf '%s\n' "$children" >"$TEST_TMPDIR/display-pids"

    case $display in
        x11)
            if [[ -n ${WAYLAND_DISPLAY+x} || ! -S /tmp/.X11-unix/X${DISPLAY#:} ]]; then
                printf 'The X11 test expected a private socket for %s and no Wayland display.\n' "$DISPLAY" >&2
                exit 1
            fi
            coproc CLIENT { exec stdbuf -oL xev -name 'Display test' -event focus -event keyboard; }
            events=${CLIENT[0]}
            printf 'Waiting for the X11 client to receive keyboard focus.\n'
            wait_for_line 'FocusIn event,*' <&"$events"
            window=$(xdotool getwindowfocus)
            [[ $(xprop -id "$window" -notype WM_NAME) == 'WM_NAME = "Display test"' ]]
            xdotool key --delay 0 a
            printf 'Waiting for the X11 client to receive the a key.\n'
            wait_for_line '*keysym 0x61, a*' <&"$events"
            ;;
        wayland)
            [[ -z ${DISPLAY+x} && -S $SWAYSOCK && -S $XDG_RUNTIME_DIR/$WAYLAND_DISPLAY ]]
            coproc CLIENT { exec stdbuf -oL wev; }
            events=${CLIENT[0]}
            # Keep the virtual keyboard connected while wev takes keyboard focus.
            mkfifo "$TEST_TMPDIR/virtual-keyboard"
            wtype - <"$TEST_TMPDIR/virtual-keyboard" &
            keyboard_pid=$!
            exec {keyboard_input}>"$TEST_TMPDIR/virtual-keyboard"
            wait_for_line '*wl_keyboard*enter*' <&"$events"
            swaymsg -t get_tree | jq -e 'any(.. | objects; .focused == true and .app_id == "wev")' >/dev/null
            printf 'a' >&"$keyboard_input"
            exec {keyboard_input}>&-
            wait "$keyboard_pid"
            wait_for_line "*utf8: 'a'*" <&"$events"
            ;;
    esac
    exit 42
fi

launcher=$1
display=$2
runtime=$3
status=0
"$launcher" "$display" "$runtime" "$0" --client "$display" || status=$?
if [[ $status != 42 ]]; then
    printf 'The %s display test exited with status %s. The window and input checks return 42 when they pass.\n' \
        "$display" "$status" >&2
    exit 1
fi

read -r -a display_pids <"$TEST_TMPDIR/display-pids" || true
if [[ ${#display_pids[@]} == 0 ]]; then
    echo 'The test found no display process.' >&2
    exit 1
fi
for pid in "${display_pids[@]}"; do
    if kill -0 "$pid" 2>/dev/null; then
        printf 'The display process %s survived the test.\n' "$pid" >&2
        exit 1
    fi
done
