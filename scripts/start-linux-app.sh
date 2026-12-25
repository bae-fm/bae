#!/usr/bin/env bash
# Start a release's AppImage of the Linux app with no library, wait for its
# welcome screen, save a picture of the display and close the app. Fails when the
# app exits or shows no welcome screen within a minute.
# Usage: start-linux-app.sh APPIMAGE PICTURE
set -euo pipefail

# shellcheck source=scripts/linux-app-session.sh
source "$(dirname "$0")/linux-app-session.sh"
enter_session "$0" "$@"
shift

program=$(realpath "$1")
make_session "$2"
start_app "$program"
await_shown 'Create new library…'
import -window root "$picture"
close_app
cat "$log"
echo "$(basename "$program") opened its window"
