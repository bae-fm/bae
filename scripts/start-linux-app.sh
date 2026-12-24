#!/usr/bin/env bash
# Start a release's AppImage of the Linux app, wait for its window, save a
# picture of the display and close the app. Fails when the app exits or shows no
# window within a minute.
# Usage: start-linux-app.sh APPIMAGE PICTURE
set -euo pipefail

# shellcheck source=scripts/linux-app-session.sh
source "$(dirname "$0")/linux-app-session.sh"
enter_session "$0" "$@"
shift

program=$(realpath "$1")
picture=$2
make_session
log="$home/app.log"
start_app "$program" "$log"
await_window "$log"
import -window root "$picture"
close_app "$log"
cat "$log"
echo "$(basename "$program") opened its window"
