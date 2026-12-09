#!/bin/sh
set -eu

if [ "${BAE_SKIP_RUST_BRIDGE:-NO}" = YES ]; then
  exit 0
fi

# Scheme pre-actions inherit Xcode settings for every Apple platform. Cargo
# build scripts treat several of those names as compiler inputs, so run the
# bridge build with only the host settings it actually needs.
#
# The FFmpeg variables must survive the scrub when the environment carries
# them: CI stages the dist outside the repo (/opt/bae-ffmpeg) and exports
# FFMPEG_DIR & co., while local checkouts rely on .cargo/config.toml's
# relative bae-ffmpeg/dist. Dropping them here changes ffmpeg-sys' build
# fingerprint between the workflow's direct bridge build and this pre-action,
# forcing a rebuild in an environment that can no longer find the headers.
#
# BUILDS_TOKENS survives too: it names the build's core token pipe, by which
# the bridge's helper programs (scripts/token.sh) ask the token pool for tokens
# of the build's job. BUILDS_TOKEN_LENDER survives with it: it names the
# request of the `builds token` that runs the build, when one does, whose tokens
# those helper programs borrow first. Neither is a cargo fingerprint input, so
# keeping them forces no rebuild.
#
# BAE_RELEASE_BUILD survives so a pre-action build of the release workflow
# stays a release build (bae-bridge/build-macos.sh).
#
# TERM survives too: run.sh runs this in a terminal on a cold checkout, and
# cargo with no TERM still draws its progress bar but never erases it.
if [ "${BAE_MACOS_PREPARE_CLEAN_ENV:-0}" != 1 ]; then
  set -- \
    HOME="$HOME" \
    USER="${USER:-}" \
    PATH="$PATH" \
    TMPDIR="${TMPDIR:-/tmp}" \
    DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}" \
    CONFIGURATION="${CONFIGURATION:-Debug}" \
    BAE_BRIDGE_FEATURES="${BAE_BRIDGE_FEATURES:-oauth-providers,cloudkit,cast}" \
    BAE_MACOS_PREPARE_CLEAN_ENV=1
  for var in MACOSX_DEPLOYMENT_TARGET FFMPEG_DIR PKG_CONFIG_PATH LIBRARY_PATH \
    DYLD_LIBRARY_PATH BINDGEN_EXTRA_CLANG_ARGS C_INCLUDE_PATH TERM BUILDS_TOKENS \
    BUILDS_TOKEN_LENDER BAE_RELEASE_BUILD; do
    eval "val=\${$var:-}"
    if [ -n "$val" ]; then
      set -- "$@" "$var=$val"
    fi
  done
  exec env -i "$@" "$0"
fi

# Xcode launched via the Dock does not source the interactive shell profile.
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_ROOT=$(dirname "$SCRIPT_DIR")
cd "$REPO_ROOT"

if [ "$CONFIGURATION" = Release ]; then
  ./bae-bridge/build-macos.sh --release
else
  ./bae-bridge/build-macos.sh
fi
