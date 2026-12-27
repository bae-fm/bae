#!/usr/bin/env bash
# Installs the full debug APK on the connected phone, keeping its data:
# ANDROID_SERIAL's phone, else the first that adb lists. Opens nothing, and
# never picks or boots an emulator.
# `builds-next bazel run //apps/bae-android/app:install` builds the APK and runs
# this with the paths of adb and the APK.
set -euo pipefail

adb=$1 apk=$2

# Split on tabs: a wireless device's name can hold spaces.
if [[ -z "${ANDROID_SERIAL:-}" ]]; then
    ANDROID_SERIAL=$("$adb" devices | awk -F'\t' '$2 == "device" && $1 !~ /^emulator-/ { print $1; exit }')
fi
if [[ -z "$ANDROID_SERIAL" ]]; then
    echo "No phone is connected to adb, so the APK is built and not installed:"
    "$adb" devices -l
    echo "A phone on wireless debugging that adb discovers but can't reach (adb mdns services)"
    echo "usually needs pairing again: Wireless debugging > Pair device with pairing code,"
    echo "then 'adb pair <ip:port> <code>'."
    echo "APK: $(realpath "$apk")"
    exit 0
fi

# The APK carries the bridge for arm64 phones alone.
abi=$("$adb" -s "$ANDROID_SERIAL" shell getprop ro.product.cpu.abi | tr -d '\r')
if [[ "$abi" != arm64-v8a ]]; then
    echo "The phone $ANDROID_SERIAL is $abi, and the APK runs on arm64-v8a phones only." >&2
    exit 1
fi
echo "Installing on $ANDROID_SERIAL"
"$adb" -s "$ANDROID_SERIAL" install -r "$apk"
