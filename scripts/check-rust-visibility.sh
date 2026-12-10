#!/usr/bin/env sh
# Fails on restricted-path visibility (`pub(in path)`) in Rust files: the files
# named as arguments, or with none every Rust file of the tree: in a git
# checkout the files git tracks or would track, and elsewhere, such as a Bazel
# test's runfiles, which hold exactly the check's inputs, every one.
set -eu

cd "$(dirname "$0")/.."

rust_files() {
    if [ "$#" -gt 0 ]; then
        printf '%s\0' "$@"
    elif [ -e .git ]; then
        git ls-files -co --exclude-standard -z -- '*.rs'
    else
        find -L . -name '*.rs' -type f -print0
    fi
}

matches=$(
    rust_files "$@" \
        | xargs -0 grep -nHE 'pub[[:space:]]*\([[:space:]]*in([[:space:]]|::)' ||
        true
)

if [ -n "$matches" ]; then
    printf '%s\n' "$matches"
    printf '%s\n' \
        'restricted-path visibility is forbidden; move the item under its owner and use private or pub(super) access' >&2
    exit 1
fi
