# shellcheck shell=bash
# What the scripts that open the Linux app share (start-linux-app.sh,
# upgrade-linux-app.sh), which source this file: a display with a window manager,
# a session bus and a new keyring in a home folder of the script's own, and waits
# that fail with what they last saw.

# Run the calling script again on a display and a session bus of its own, unless
# it already runs there. Usage: enter_session "$0" "$@"
enter_session() {
    local script=$1
    shift
    if [[ "${1:-}" != --inside ]]; then
        exec xvfb-run --auto-servernum --server-args='-screen 0 1280x800x24' \
            dbus-run-session -- "$script" --inside "$@"
    fi
}

# Run a command each second until it succeeds. The command leaves what it saw in
# `seen`. Fails after the limit, with the last `seen`.
# Usage: wait_for SECONDS DESCRIPTION COMMAND...
wait_for() {
    local limit=$1 what=$2 second
    shift 2
    seen=
    for ((second = 0; second < limit; second++)); do
        if "$@"; then
            return 0
        fi
        sleep 1
    done
    echo "Waited $limit s for $what. Last seen: ${seen:-nothing}" >&2
    return 1
}

# Make the app's home folder, with a new keyring and a window manager, and delete
# the folder when the script ends. The app takes X11 when no Wayland display is
# named, and Mesa draws on the CPU, since the runner has no GPU.
make_session() {
    home=$(mktemp -d)
    trap 'rm -rf "$home"' EXIT
    mkdir -m 700 "$home/runtime"
    unset WAYLAND_DISPLAY
    export HOME="$home" XDG_RUNTIME_DIR="$home/runtime"
    # The password of the new keyring is empty.
    echo | gnome-keyring-daemon --daemonize --unlock --components=secrets
    openbox >/dev/null 2>&1 &
    wait_for 30 "the window manager" window_manager_runs
}

window_manager_runs() {
    seen=$(wmctrl -m 2>&1)
}

# Start the program with its output on a terminal, which is when it writes its
# log, and keep the output in a file. Sets `app` to the process to wait for,
# which ends with the program's status once the program and the processes it
# started have ended, the update helper it starts as it quits among them.
# Usage: start_app PROGRAM LOG
start_app() {
    local command
    # The terminal hangs up, which ends the helper, when its shell ends. The
    # program and what it starts inherit a pipe on descriptor 4, and `cat` ends,
    # and with it the shell, once none of them has it open. The terminal's
    # shell, not this one, expands PIPESTATUS.
    # shellcheck disable=SC2016
    printf -v command 'exec 3>&1; %q 4>&1 1>&3 3>&- | cat; exit ${PIPESTATUS[0]}' "$1"
    # `script` ends with the status of the command it ran.
    SHELL=/bin/bash script -qfec "$command" "$2" >/dev/null </dev/null &
    app=$!
}

# Wait for the app's window. Fails when the app exits first.
# Usage: await_window LOG
await_window() {
    wait_for 60 "the app's window" window_shows "$1"
    # The window appears before its first frame.
    sleep 3
}

window_shows() {
    if ! kill -0 "$app" 2>/dev/null; then
        cat "$1" >&2
        echo "The app exited before it showed a window" >&2
        exit 1
    fi
    seen=$(xwininfo -root -tree)
    # Both editions title the window bae, and its class starts with this id.
    grep -qF '("fm.bae.desktop' <<<"$seen"
}

# Ask the app's window to close, as a person does, and wait for the app to quit.
# Usage: close_app LOG
close_app() {
    wmctrl -c bae
    wait_for 60 "the app to quit" app_quit
    if ! wait "$app"; then
        cat "$1" >&2
        echo "The app failed as it quit" >&2
        return 1
    fi
}

app_quit() {
    seen="process $app still runs"
    ! kill -0 "$app" 2>/dev/null
}
