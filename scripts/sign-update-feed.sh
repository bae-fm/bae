#!/usr/bin/env bash
# Sign an update feed of a release for the desktop app's updater, which verifies
# the signature of "<tag>\n<channel>\n" followed by the feed's bytes. Writes the
# 64-byte Ed25519 signature to FEED.sig and verifies it with the public key.
# Usage: sign-update-feed.sh TAG CHANNEL FEED PRIVATE_KEY_FILE   (PEM)
set -euo pipefail

tag=$1
channel=$2
feed=$3
private_key=$4

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
{
    printf '%s\n%s\n' "$tag" "$channel"
    cat "$feed"
} > "$work/signed"
openssl pkeyutl -sign -rawin -inkey "$private_key" -in "$work/signed" -out "$feed.sig"
openssl pkey -in "$private_key" -pubout -out "$work/public.pem"
openssl pkeyutl -verify -rawin -pubin -inkey "$work/public.pem" -in "$work/signed" -sigfile "$feed.sig"
