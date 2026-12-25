#!/usr/bin/env bash
# Sign each update feed of a release with BAE_UPDATE_PRIVATE_KEY (PEM): each
# DIR/releases.<channel>.json gets its .sig beside it (sign-update-feed.sh).
# Usage: sign-release-feeds.sh TAG DIR   (with the key in the environment)
set -euo pipefail

tag=$1
dir=$2

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
printf '%s\n' "$BAE_UPDATE_PRIVATE_KEY" > "$work/update.pem"
for feed in "$dir"/releases.*.json; do
    channel=${feed##*/releases.}
    "$(dirname "$0")/sign-update-feed.sh" "$tag" "${channel%.json}" "$feed" "$work/update.pem"
done
