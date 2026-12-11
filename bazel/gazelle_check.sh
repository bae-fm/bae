#!/usr/bin/env bash
# gazelle_check.sh <gazelle diff runner> <runner to rewrite them> <file>...
#
# Fails when the BUILD files that a Gazelle runner writes differ from what
# Gazelle would write now. It copies each named file (the source folders' files
# and BUILD files, the BUILD files above them whose directives Gazelle reads,
# and any lock Gazelle resolves imports against) to the same path in a new
# folder, runs Gazelle there in diff mode, and prints the diff.
set -euo pipefail

runner="$1"
rewrite="$2"
shift 2

tree="$(mktemp -d "${TEST_TMPDIR:-/tmp}/gazelle.XXXXXX")"
for file in "$@"; do
    mkdir -p "$tree/$(dirname "$file")"
    cp "$file" "$tree/$file"
done

# Gazelle's diff mode prints a unified diff for each BUILD file it would
# change.
status=0
output="$(BUILD_WORKSPACE_DIRECTORY="$tree" "$runner" 2>&1)" || status=$?
if [ "$status" -ne 0 ] || grep -qE '^(\+\+\+|---) ' <<<"$output"; then
    echo "$output"
    echo "Gazelle's BUILD files are stale: run builds bazel run $rewrite" >&2
    exit 1
fi
