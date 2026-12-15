#!/bin/sh
# run-environment-audit.sh <audit> <sources> <index store>...
#
# Runs swiftui-environment-audit over the Swift files under <sources>. The audit
# reads one index store, and a Bazel build writes one for each module, so this
# merges them: a unit or a record is a file named for its content, which two
# stores that hold the same one write alike.
set -eu
audit=$1
sources=$2
shift 2

merged=$(mktemp -d)
trap 'rm -rf "$merged"' EXIT
mkdir -p "$merged/v5"
for store in "$@"; do
    cp -R "$store/v5/." "$merged/v5/"
    # The store's files are read-only, and the next store writes some alike.
    chmod -R u+w "$merged"
done
"$audit" --index-store-path "$merged" "$sources"
