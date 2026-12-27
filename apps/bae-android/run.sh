#!/usr/bin/env bash
# Builds the Android app's full debug APK for arm64 phones with Bazel and
# installs it on the connected phone, keeping its data, when one is connected
# (ANDROID_SERIAL's, else the first adb lists). Opens nothing, and never boots
# an emulator (apps/bae-android/app/install.sh).
set -euo pipefail

if [[ $# -gt 0 ]]; then
    echo "Usage: $0" >&2
    exit 2
fi
cd "$(dirname "$0")/../.."
exec builds-next bazel run //apps/bae-android/app:install
