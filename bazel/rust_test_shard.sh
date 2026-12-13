#!/bin/sh
# Runs one shard of a Rust test binary (bazel/rust_test.bzl): every nth of the
# tests that the arguments select, n being Bazel's shard count.
#
# Usage: rust_test_shard.sh BINARY [LIBTEST_ARGUMENT...]
set -euf

binary=$1
shift

# Without this file Bazel fails a sharded test, as one whose runner would run
# every test in every shard.
: >"$TEST_SHARD_STATUS_FILE"

listed=$("$binary" --list --format terse "$@")
tests=$(printf '%s\n' "$listed" | sed -n 's/: test$//p' |
    awk -v shards="$TEST_TOTAL_SHARDS" -v shard="$TEST_SHARD_INDEX" \
        '(NR - 1) % shards == shard')
# The binary would run every test if it were given no name.
[ -n "$tests" ] || exit 0

# The run takes the flags and not the filters, which the listing has applied.
skipped=
for argument in "$@"; do
    shift
    if [ -n "$skipped" ]; then
        skipped=
        continue
    fi
    case $argument in
    --skip) skipped=1 ;;
    --skip=*) ;;
    -*) set -- "$@" "$argument" ;;
    esac
done

# A test's name has no space, so each word of the list is one name.
# shellcheck disable=SC2086
exec "$binary" --exact "$@" $tests
