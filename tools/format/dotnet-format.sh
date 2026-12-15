#!/usr/bin/env bash
# The pinned SDK's `dotnet format whitespace` over bae-avalonia's project; the
# arguments follow the project (--include <file>..., or --verify-no-changes).
set -euo pipefail
# --- begin runfiles.bash initialization v3 ---
set +e; f=bazel_tools/tools/bash/runfiles/runfiles.bash
source "${RUNFILES_DIR:-/dev/null}/$f" 2>/dev/null ||
    source "$(grep -sm1 "^$f " "${RUNFILES_MANIFEST_FILE:-/dev/null}" | cut -f2- -d' ')" 2>/dev/null ||
    source "$0.runfiles/$f" 2>/dev/null ||
    { echo >&2 "dotnet-format: cannot find $f"; exit 1; }
f=; set -e
# --- end runfiles.bash initialization v3 ---
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
# rlocation, not an env attribute: rules_lint runs this tool from //:format,
# where no env attribute of this binary applies.
exec "$(rlocation dotnet_sdk/dotnet)" format whitespace apps/bae-avalonia/bae-avalonia.csproj "$@"
