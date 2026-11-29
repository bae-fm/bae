#!/bin/bash
# Runs scripts/cargo.sh for a host tool of the iOS build, such as the bindings
# or theme generator, from the repo root. It builds for macOS with the macOS SDK
# and deployment target and none of the iOS settings that build-ios.sh and Xcode
# set: cc-built dependencies watch these variables, so a host tool built with
# them would rebuild what an earlier build compiled.
#
# Usage: bae-bridge/ios-host-cargo.sh <cargo arguments>...
set -euo pipefail

cd "$(dirname "$0")/.."
exec env -u IPHONEOS_DEPLOYMENT_TARGET \
    -u RUSTFLAGS \
    -u CARGO_ENCODED_RUSTFLAGS \
    -u BINDGEN_EXTRA_CLANG_ARGS \
    SDKROOT="$(xcrun --sdk macosx --show-sdk-path)" \
    MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-14.0}" \
    ./scripts/cargo.sh "$@"
