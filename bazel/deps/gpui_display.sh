#!/bin/bash
set -euo pipefail

wait_for_openbox() {
    local line
    while IFS= read -r line; do
        if [[ $line == ready ]]; then
            return 0
        fi
        printf '%s\n' "$line" >&2
    done
    echo 'Openbox exited before it reported readiness.' >&2
    return 1
}

start_display() {
    local display=$1
    shift
    export HOME=/run/home XDG_RUNTIME_DIR=/run/runtime TMPDIR=/tmp
    export XDG_CONFIG_HOME=/run/config XDG_CACHE_HOME=/run/cache XDG_DATA_HOME=/run/data
    export XDG_STATE_HOME=/run/state XDG_CONFIG_DIRS=/run/config XDG_DATA_DIRS="$display_root/usr/share"
    export FONTCONFIG_FILE=/run/fonts.conf
    export XKB_CONFIG_ROOT="$display_root/usr/share/X11/xkb"
    export XLOCALEDIR="$display_root/usr/share/X11/locale"
    unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET SWAYSOCK XAUTHORITY
    unset DBUS_SESSION_BUS_ADDRESS DBUS_SYSTEM_BUS_ADDRESS SESSION_MANAGER

    case $display in
        x11)
            export XAUTHORITY=/run/Xauthority
            touch "$XAUTHORITY"
            cookie=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
            xauth add :0 MIT-MAGIC-COOKIE-1 "$cookie"

            # Xvfb reads the cookie from the file and reports its selected display.
            printf 'Waiting for Xvfb to report its display number.\n'
            read -r display_number < <(
                exec Xvfb -displayfd 1 -auth "$XAUTHORITY" -nolisten tcp -noreset \
                    -screen 0 1280x800x24 -fp built-ins -xkbdir "$XKB_CONFIG_ROOT" \
                    -extension GLX
            )
            export DISPLAY=:$display_number
            xauth add "$DISPLAY" MIT-MAGIC-COOKIE-1 "$cookie"

            cat >/run/openbox.xml <<'CONF'
<openbox_config xmlns="http://openbox.org/3.4/rc">
  <theme><name>Clearlooks</name></theme>
  <menu><file>/run/menu.xml</file></menu>
</openbox_config>
CONF
            printf '<openbox_menu xmlns="http://openbox.org/3.4/menu"/>\n' >/run/menu.xml
            printf 'Waiting for Openbox to manage display %s.\n' "$DISPLAY"
            wait_for_openbox < <(
                exec openbox --config-file /run/openbox.xml --startup '/bin/echo ready'
            )
            ;;
        wayland)
            export WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 WLR_RENDERER=pixman
            export SWAYSOCK="$XDG_RUNTIME_DIR/sway.sock"
            cat >/run/sway.conf <<'CONF'
xwayland disable
swaybg_command -
exec printf '%s\n' "$WAYLAND_DISPLAY"
CONF
            read -r WAYLAND_DISPLAY < <(exec sway -c /run/sway.conf)
            export WAYLAND_DISPLAY
            swaymsg -t get_version >/dev/null
            ;;
    esac
    exec "$@"
}

if [[ ${1:-} == --inside ]]; then
    shift
    start_display "$@"
fi

display=$1
display_root=$PWD/${2%/usr/bin/sway}
shift 2
export display_root
export PATH="$display_root/usr/bin:/usr/bin:/bin"
export LD_LIBRARY_PATH="$display_root/usr/lib/x86_64-linux-gnu:$LD_LIBRARY_PATH"

umask 077
session=$(mktemp -d "$TEST_TMPDIR/display.XXXXXXXX")
trap 'rm -rf "$session"' EXIT
mkdir -p "$session"/{run/home,run/runtime,shm,tmp/.X11-unix}
chmod 1777 "$session/tmp/.X11-unix"
ln -s "$display_root/usr/share/fonts" "$session/run/fonts"
cat >"$session/run/fonts.conf" <<'CONF'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <dir>/run/fonts</dir>
  <cachedir>/run/cache/fontconfig</cachedir>
</fontconfig>
CONF

x11_mounts=()
if [[ $display == x11 ]]; then
    # Xvfb invokes /usr/bin/xkbcomp by its compiled-in path.
    mkdir "$session/xkb-bin"
    ln -s "$display_root/usr/bin/xkbcomp" "$session/xkb-bin/xkbcomp"
    x11_mounts+=(--overlay-src "$session/xkb-bin" --overlay-src /usr/bin --ro-overlay /usr/bin)
fi

# A private /tmp contains Xvfb's fixed socket paths. The PID namespace ends
# the compositors and their children when the test process exits.
bwrap --die-with-parent --unshare-user --unshare-pid --as-pid-1 --unshare-net --unshare-ipc \
    --ro-bind / / --bind "$session/tmp" /tmp --bind "$session/run" /run \
    --dev /dev --bind "$session/shm" /dev/shm \
    --ro-bind "$TEST_SRCDIR" "$TEST_SRCDIR" --bind "$TEST_TMPDIR" "$TEST_TMPDIR" \
    "${x11_mounts[@]}" --chdir "$PWD" \
    -- /bin/bash "$0" --inside "$display" "$@" &
sandbox_pid=$!
trap 'kill "$sandbox_pid" 2>/dev/null || true; wait "$sandbox_pid" || true; exit 143' TERM
trap 'kill "$sandbox_pid" 2>/dev/null || true; wait "$sandbox_pid" || true; exit 130' INT
wait "$sandbox_pid"
