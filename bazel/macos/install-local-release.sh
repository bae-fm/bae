#!/usr/bin/env bash
# bazel run //apps/bae-macos:install-local-release
# bazel run //apps/bae-gpui:install-local-release
#
# Installs the local release of an app, the one app in $APP_ARCHIVE, as the
# person's test copy in ~/Applications/bae-test: it copies the app beside the
# installed one, asks the running copy to quit, and replaces the installed copy
# with the new one. It opens nothing.
set -euo pipefail

# --- begin runfiles.bash initialization v3 ---
set +e; f=bazel_tools/tools/bash/runfiles/runfiles.bash
source "${RUNFILES_DIR:-/dev/null}/$f" 2>/dev/null ||
    source "$(grep -sm1 "^$f " "${RUNFILES_MANIFEST_FILE:-/dev/null}" | cut -f2- -d' ')" 2>/dev/null ||
    source "$0.runfiles/$f" 2>/dev/null ||
    { echo >&2 "install-local-release: cannot find $f"; exit 1; }
f=; set -e
# --- end runfiles.bash initialization v3 ---

archive=$(rlocation "$APP_ARCHIVE")
unpacked=$(mktemp -d)
trap 'rm -rf "$unpacked"' EXIT
ditto -x -k "$archive" "$unpacked"
built=$(find "$unpacked" -maxdepth 1 -name '*.app')
app="$HOME/Applications/bae-test/$(basename "$built")"
new="$app.new"

mkdir -p "$(dirname "$app")"
rm -rf "$new"
ditto "$built" "$new"
bundle=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$new/Contents/Info.plist")

running() {
    local answer
    answer=$(osascript -e "application id \"$bundle\" is running") ||
        { echo "install-local-release: asking macOS whether $bundle runs failed; the new app is at $new" >&2; exit 1; }
    [ "$answer" = true ]
}

# macOS knows no app by the ID before the first install.
if [ -d "$app" ] && running; then
    echo "install-local-release: quitting the running $bundle" >&2
    osascript -e "tell application id \"$bundle\" to quit" >/dev/null ||
        { echo "install-local-release: asking $bundle to quit failed; the new app is at $new" >&2; exit 1; }
    # Half a second between checks, for up to 30 seconds.
    for _ in $(seq 60); do
        running || break
        sleep 0.5
    done
    if running; then
        echo "install-local-release: $bundle still runs after being asked to quit; the new app is at $new" >&2
        exit 1
    fi
fi

rm -rf "$app"
mv "$new" "$app"
# Finder sorts the copy by when it arrived, not when Bazel built it.
touch "$app"
echo "install-local-release: installed $app" >&2
