#!/usr/bin/env bash
# gazelle_check.sh <gazelle diff runner> <file>...
#
# Fails when the BUILD files that Gazelle writes for bae-android's source
# folders differ from what Gazelle would write now. It copies each named file
# (the folders' Kotlin sources and BUILD files, the BUILD files above them
# whose directives Gazelle reads, MODULE.bazel and the Maven lock) to the same
# path in a new folder, runs Gazelle there in diff mode, and prints the diff.
set -euo pipefail

runner="$1"
shift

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
    echo "Gazelle's BUILD files for bae-android are stale: run builds bazel run //bae-android:gazelle" >&2
    exit 1
fi
