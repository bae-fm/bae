#!/usr/bin/env bash
# The pinned ktlint, on the pinned JDK.
set -euo pipefail
# --- begin runfiles.bash initialization v3 ---
set +e; f=bazel_tools/tools/bash/runfiles/runfiles.bash
source "${RUNFILES_DIR:-/dev/null}/$f" 2>/dev/null ||
    source "$(grep -sm1 "^$f " "${RUNFILES_MANIFEST_FILE:-/dev/null}" | cut -f2- -d' ')" 2>/dev/null ||
    source "$0.runfiles/$f" 2>/dev/null ||
    { echo >&2 "ktlint: cannot find $f"; exit 1; }
f=; set -e
# --- end runfiles.bash initialization v3 ---
# rlocation, not an env attribute: rules_lint runs this tool from //:format,
# where no env attribute of this binary applies.
exec "$(rlocation remotejdk17_macos_aarch64/bin/java)" -jar "$(rlocation ktlint/file/downloaded)" "$@"
