#!/usr/bin/env bash
# Pack an AppDir of the Linux app (//apps/bae-gpui/release:<edition>.AppDir)
# with Velopack's vpk: the AppImage, named <edition>-linux-<cpu>.AppImage, and
# the full package and feed through which the app updates itself, under vpk's
# names, since the feed names the package.
# Usage: pack-linux-app.sh EDITION CPU VERSION APPDIR OUTPUT_DIR
# CPU is x64 or arm64, and VERSION is the release's 0.N.
set -euo pipefail

edition=$1
cpu=$2
version=$3
appdir=$4
output=$5

# The app's updater reads the feed of this channel (apps/bae-gpui/src/updates/release.rs).
if [[ "$edition" == bae ]]; then
    channel="linux-$cpu"
else
    channel="linux-$edition-$cpu"
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# The AppImage's runtime reads gzip, which vpk compresses with.
vpk --yes --skip-updates pack --packId "$edition" --packVersion "$version.0" --packDir "$appdir" \
    --runtime "linux-$cpu" --channel "$channel" --mainExe "$edition" --delta None --compression gzip \
    --outputDir "$work"

mkdir -p "$output"
images=("$work"/*.AppImage)
mv "${images[0]}" "$output/$edition-linux-$cpu.AppImage"
mv "$work"/*-full.nupkg "$work/releases.$channel.json" "$output/"
