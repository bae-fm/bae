#!/bin/sh
# Runs the workspace's check of columns for SQL alone over this checkout
# (tool.sh). `builds tool` points tools/sql-only-columns/built at the
# machine's build of the check for this checkout's key, copying it from another
# machine that has it or building it; in a commit hook's check it only points
# the link at a build the machine has, and fails at once, naming `builds
# setup`, when there is none.
set -eu
cd "$(dirname "$0")/../.."
"$HOME/.local/bin/builds" tool sql-only-columns >/dev/null
exec tools/sql-only-columns/built/sql-only-columns
