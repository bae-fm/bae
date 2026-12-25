# shellcheck shell=bash
# What the scripts that open the Linux app share (start-linux-app.sh,
# upgrade-linux-app.sh, open-linux-release-page.sh), which source this file: a
# display with a window manager, a session bus and a new keyring in a home folder
# of the script's own, the app's windows as a screen reader reads them, and waits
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

# Make the app's home folder, with a new keyring and a window manager, and end
# the session when the script ends. A failed script saves its picture of the
# display to PICTURE. The app takes X11 when no Wayland display is named, and
# Mesa draws on the CPU, since the runner has no GPU. Sets `home`, and `log` to
# the file that start_app keeps the app's output in.
# Usage: make_session PICTURE
make_session() {
    picture=$1
    home=$(mktemp -d)
    log="$home/app.log"
    trap 'end_session $?' EXIT
    mkdir -m 700 "$home/runtime"
    unset WAYLAND_DISPLAY
    export HOME="$home" XDG_RUNTIME_DIR="$home/runtime"
    # The services that the session bus starts use the same home.
    dbus-update-activation-environment HOME XDG_RUNTIME_DIR
    # The app describes its windows on the accessibility bus while this is on.
    gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
        --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>' >/dev/null
    # The password of the new keyring is empty.
    echo | gnome-keyring-daemon --daemonize --unlock --components=secrets
    openbox >/dev/null 2>&1 &
    wait_for 30 "the window manager" window_manager_runs
}

# Delete the home folder. After a failure, first keep what the display and the
# app last showed. Usage: end_session STATUS
end_session() {
    if [[ $1 != 0 ]]; then
        import -window root "$picture" || true
        cat "$log" >&2 || true
    fi
    # The desktop portal's document service mounts a folder there.
    if mountpoint --quiet "$home/runtime/doc"; then
        umount --lazy "$home/runtime/doc"
    fi
    rm -rf "$home"
}

window_manager_runs() {
    seen=$(wmctrl -m 2>&1)
}

# Start the program with its output on a terminal, which is when it writes its
# log, and keep the output in the log. Sets `app` to the process to wait for,
# which ends with the program's status once the program and the processes it
# started have ended, the update helper it starts as it quits among them.
# Usage: start_app PROGRAM
start_app() {
    local command
    # The terminal hangs up, which ends the helper, when its shell ends. The
    # program and what it starts inherit a pipe on descriptor 4, and `cat` ends,
    # and with it the shell, once none of them has it open. The terminal's
    # shell, not this one, expands PIPESTATUS.
    # shellcheck disable=SC2016
    printf -v command 'exec 3>&1; %q 4>&1 1>&3 3>&- | cat; exit ${PIPESTATUS[0]}' "$1"
    # `script` ends with the status of the command it ran.
    SHELL=/bin/bash script -qfec "$command" "$log" >/dev/null </dev/null &
    app=$!
}

# Wait until the app's windows show a part whose name or description is each of
# the texts. Fails when the app exits first. Usage: await_shown TEXT...
await_shown() {
    wait_for 60 "the app to show: $*" shows "$@"
}

shows() {
    local text
    if ! kill -0 "$app" 2>/dev/null; then
        echo "The app exited before it showed: $*" >&2
        exit 1
    fi
    seen=$(app_window words 2>&1) || return 1
    for text in "$@"; do
        grep -qxF -- "$text" <<<"$seen" || return 1
    done
}

# Read the app's windows or press a control in them (linux-app-window.py).
app_window() {
    "$(dirname "${BASH_SOURCE[0]}")/linux-app-window.py" "$@"
}

# Ask the app's main window to close, as a person does, and wait for the app to
# quit. Of the windows with that word in their titles, wmctrl closes the one that
# opened first.
close_app() {
    wmctrl -c bae
    wait_for 60 "the app to quit" app_quit
    if ! wait "$app"; then
        echo "The app failed as it quit" >&2
        return 1
    fi
}

app_quit() {
    seen="process $app still runs"
    ! kill -0 "$app" 2>/dev/null
}
