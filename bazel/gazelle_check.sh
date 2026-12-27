#!/usr/bin/env bash
# gazelle_check.sh <gazelle diff runner> <runner to rewrite them> <file>...
#
# Fails when the BUILD files that a Gazelle runner writes differ from what
# Gazelle would write now. It copies each named file (the source folders' files
# and BUILD files, the BUILD files above them whose directives Gazelle reads,
# and any lock Gazelle resolves imports against) to the same path in a new
# folder, runs Gazelle there in diff mode, and prints the diff. Fails with the
# runner's error when the runner fails before it compares them.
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
# change, and exits with an error when it printed one. An error with no diff is
# the runner's own, and says nothing of the BUILD files.
status=0
output="$(BUILD_WORKSPACE_DIRECTORY="$tree" "$runner" 2>&1)" || status=$?
if grep -qE '^(\+\+\+|---) ' <<<"$output"; then
    echo "$output"
    echo "Gazelle's BUILD files are stale: run builds-next bazel run $rewrite" >&2
    exit 1
fi
if [ "$status" -ne 0 ]; then
    echo "$output"
    echo "Gazelle's runner failed with exit status $status and printed no diff, so this check did not compare the BUILD files. The runner's error is above." >&2
    exit 1
fi
