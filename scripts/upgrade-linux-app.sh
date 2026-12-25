#!/usr/bin/env bash
# Check that the Linux app's AppImage updates itself to the next signed release
# at quit and leaves the library intact, against a local server that answers as
# GitHub. With `refuse`, the server's feed has one changed byte, and the app
# stages nothing and keeps its image.
#
# It runs in a container of its own as root, which may mount (the AppImage mounts
# itself): it adds the server's certificate to the system's store and, while it
# runs, names the local server github.com and api.github.com.
#
# Usage: upgrade-linux-app.sh accept|refuse APPIMAGE RELEASE_FOLDER TAG PRIVATE_KEY PICTURE
# RELEASE_FOLDER has the next version's full package and feed, TAG is its tag
# and PRIVATE_KEY is the key whose public half the app has.
set -euo pipefail

scripts=$(dirname "$0")
# shellcheck source=scripts/linux-app-session.sh
source "$scripts/linux-app-session.sh"
enter_session "$0" "$@"
shift

mode=$1
old_image=$(realpath "$2")
release=$(realpath "$3")
tag=$4
private_key=$(realpath "$5")
# The edition's name starts the image's file name, and the tag ends with the
# next version's number.
edition=$(basename "$old_image")
edition=${edition%%-*}
version="0.${tag##*.}.0"
packages=("$release"/*-full.nupkg)
package=$(basename "${packages[0]}")
feeds=("$release"/releases.*.json)
feed=$(basename "${feeds[0]}")
channel=${feed#releases.}
channel=${channel%.json}
# The updater keeps its downloads under the home of the account, not under HOME.
updates="$(getent passwd "$(id -u)" | cut -d: -f6)/.$edition-updates"

make_session "$6"
cp /etc/hosts "$home/hosts"
server=
finish() {
    local status=$?
    if [[ $status != 0 ]]; then
        cat "$home/server.log" >&2 || true
    fi
    if [[ -n "$server" ]]; then
        kill "$server" || true
    fi
    cat "$home/hosts" >/etc/hosts
    end_session "$status"
}
trap finish EXIT

mkdir "$home/release" "$home/Applications" "$home/certificate"
cp "$release/$package" "$release/$feed" "$home/release/"
"$scripts/sign-update-feed.sh" "$tag" "$channel" "$home/release/$feed" "$private_key"
if [[ "$mode" == refuse ]]; then
    # The first byte of the feed, its opening brace, becomes a space.
    printf ' ' | dd of="$home/release/$feed" bs=1 count=1 conv=notrunc status=none
fi

# An authority of the test's own, which the system trusts, signs the certificate
# of both names.
(
    cd "$home/certificate"
    openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj '/CN=bae upgrade test' -keyout authority.key -out authority.pem
    openssl req -newkey rsa:2048 -nodes -subj '/CN=github.com' -keyout server.key -out server.csr
    printf '%s\n' 'subjectAltName=DNS:github.com,DNS:api.github.com' 'extendedKeyUsage=serverAuth' \
        'basicConstraints=CA:FALSE' >server.extensions
    openssl x509 -req -days 1 -in server.csr -CA authority.pem -CAkey authority.key -CAcreateserial \
        -extfile server.extensions -out server.pem
) 2>/dev/null
cp "$home/certificate/authority.pem" /usr/local/share/ca-certificates/bae-upgrade-test.crt
update-ca-certificates >/dev/null
echo '127.0.0.1 github.com api.github.com' >>/etc/hosts
python3 "$scripts/serve-test-release.py" --folder "$home/release" --tag "$tag" \
    --certificate "$home/certificate/server.pem" --key "$home/certificate/server.key" 2>"$home/server.log" &
server=$!
server_listens() {
    seen="nothing listens on port 443"
    (exec 3<>/dev/tcp/127.0.0.1/443) 2>/dev/null
}
wait_for 10 "the local server" server_listens

image="$home/Applications/$(basename "$old_image")"
cp "$old_image" "$image"
chmod u+x "$image"
rm -rf "$updates"

# The folders of the updater's storage, which has one for each image.
update_folders() {
    if [[ -d "$updates" ]]; then
        find "$updates" -mindepth 2 -maxdepth 2 -type d
    fi
}

checksum() {
    sha256sum "$1" | cut -d' ' -f1
}

# The updater logs why it refused a release.
refused() {
    seen=$(tail -n 5 "$log")
    grep -qF 'The update feed signature is invalid' "$log"
}

# The main window over the empty library: the title bar's tabs, the empty state's
# button and the playback bar's, under the frame that openbox draws.
library_shown() {
    await_shown Library Import 'Import folder…' Play
}

start_app "$image"
await_shown 'Create new library…'

if [[ "$mode" == refuse ]]; then
    wait_for 60 "the app to refuse the feed" refused
    import -window root "$picture"
    close_app
    [[ -z "$(update_folders | grep '/package-' || true)" ]] || { echo "The app staged a package" >&2; exit 1; }
    [[ "$(checksum "$image")" == "$(checksum "$old_image")" ]] || { echo "The image changed" >&2; exit 1; }
    echo "$edition refused a changed feed and kept its image"
    exit 0
fi

app_window press 'Create new library…'
await_shown 'Your name'
xdotool type --delay 50 'Upgrade test'
app_window press 'Create'
library_shown
stores=("$HOME"/.bae/stores/*/store.db)
store=${stores[0]}

# The package is staged when the updater's storage has its folder and no other.
staged() {
    local folders
    mapfile -t folders < <(update_folders)
    seen="the folders ${folders[*]}"
    ((${#folders[@]} == 1)) && [[ "${folders[0]##*/}" == package-* ]] &&
        cmp -s "${folders[0]}/$package" "$release/$package"
}
wait_for 120 "the staged package" staged
close_app

# The image that the package installs.
unzip -p "$release/$package" "lib/app/$edition.AppImage" >"$home/next.AppImage"
next=$(checksum "$home/next.AppImage")
installed() {
    seen="the image's SHA-256 $(checksum "$image" 2>/dev/null || true), and not $next"
    [[ "$(checksum "$image" 2>/dev/null || true)" == "$next" ]]
}
wait_for 60 "the update to install" installed
mkdir "$home/extracted"
(cd "$home/extracted" && "$image" --appimage-extract usr/bin/sq.version >/dev/null)
grep -qF "<version>$version</version>" "$home/extracted/squashfs-root/usr/bin/sq.version" ||
    { cat "$home/extracted/squashfs-root/usr/bin/sq.version" >&2; echo "The installed image does not name $version" >&2; exit 1; }

# The installed image's program has the older version stamped, so its updater
# logs a configuration error at launch.
start_app "$image"
library_shown
import -window root "$picture"
close_app
[[ -f "$store" ]] || { echo "The library's database is gone" >&2; exit 1; }
python3 "$scripts/check-library-integrity.py" "$store"

rm "$image"
[[ -f "$store" ]] || { echo "Deleting the image deleted the library's database" >&2; exit 1; }
echo "$edition updated itself to $version and kept its library"
