#!/usr/bin/env bash
# Check that the Linux app's AppImage, in a folder that bae cannot write to, opens
# the Linux releases' page for *Check for updates…* and names the download. The
# folder is mounted read-only, since root may write to a folder of any mode.
#
# The desktop's own portal opens the page. A stand-in for the browser records the
# address. It runs in a container of its own as root, which may mount (the
# AppImage mounts itself).
#
# Usage: open-linux-release-page.sh APPIMAGE PICTURE
set -euo pipefail

# shellcheck source=scripts/linux-app-session.sh
source "$(dirname "$0")/linux-app-session.sh"
enter_session "$0" "$@"
shift

original=$(realpath "$1")
# The image's file name starts with the edition's name and ends with the CPU's.
name=$(basename "$original" .AppImage)
make_session "$2"
applications="$home/Applications"
finish() {
    local status=$?
    if mountpoint --quiet "$applications"; then
        umount --lazy "$applications"
    fi
    end_session "$status"
}
trap finish EXIT

mkdir "$applications"
cp "$original" "$applications/"
image="$applications/$(basename "$original")"
chmod u+x "$image"
mount --bind "$applications" "$applications"
mount -o remount,bind,ro "$applications"

# The portal opens a page in the default browser. Without a desktop's name it
# reads which program shows its dialogs from portals.conf.
opened="$home/opened"
mkdir -p "$home/.config/xdg-desktop-portal" "$home/.local/share/applications"
printf '%s\n' '[preferred]' 'default=gtk' >"$home/.config/xdg-desktop-portal/portals.conf"
printf '%s\n' '#!/bin/sh' "printf '%s\n' \"\$1\" >>'$opened'" >"$home/browser"
chmod +x "$home/browser"
printf '%s\n' '[Desktop Entry]' 'Type=Application' 'Name=Browser' "Exec=$home/browser %u" \
    'MimeType=x-scheme-handler/https;' >"$home/.local/share/applications/browser.desktop"
printf '%s\n' '[Default Applications]' 'x-scheme-handler/https=browser.desktop' >"$home/.config/mimeapps.list"

page='https://github.com/bae-fm/bae/releases?q=linux-v'
page_opened() {
    seen=$(cat "$opened" 2>&1) && [[ "$seen" == "$page" ]]
}

start_app "$image"
await_shown 'Create new library…'
app_window press bae
await_shown 'Check for updates…'
app_window press 'Check for updates…'
wait_for 30 "the browser to open $page" page_opened
await_shown 'Download the new version' "Choose the ${name%%-*} download for Linux, ${name##*-}."
import -window root "$picture"
close_app
echo "$name opened the release page"
