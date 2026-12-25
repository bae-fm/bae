#!/usr/bin/env bash
# Fail when BAE_UPDATE_PUBLIC_KEY is not the public half of
# BAE_UPDATE_PRIVATE_KEY (PEM): the app verifies each update feed with the
# public key, so the private key that signs the feeds must be its other half.
# Usage: check-update-keys.sh   (with both keys in the environment)
set -euo pipefail

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
printf '%s\n' "$BAE_UPDATE_PRIVATE_KEY" > "$work/update.pem"
public="$("$(dirname "$0")/update-public-key.sh" "$work/update.pem")"
# `tr`, because macOS's bash has no `${var,,}`, and its `[[` then lets a
# mismatch pass.
if [[ "$public" != "$(tr 'A-F' 'a-f' <<< "$BAE_UPDATE_PUBLIC_KEY")" ]]; then
    echo "::error::BAE_UPDATE_PUBLIC_KEY is not the public half of BAE_UPDATE_PRIVATE_KEY." >&2
    exit 1
fi
