#!/bin/sh
# Runs one shard of a Rust test binary (bazel/rust_test.bzl): every nth of the
# tests that the arguments select, n being Bazel's shard count.
#
# Usage: rust_test_shard.sh BINARY [LIBTEST_ARGUMENT...]
set -euf

binary=$1
shift
. bazel/libtest_filter.sh

# Without this file Bazel fails a sharded test, as one whose runner would run
# every test in every shard.
: >"$TEST_SHARD_STATUS_FILE"

listed=$("$binary" --list --format terse "$@")
tests=$(printf '%s\n' "$listed" | sed -n 's/: test$//p' |
    awk -v shards="$TEST_TOTAL_SHARDS" -v shard="$TEST_SHARD_INDEX" \
        '(NR - 1) % shards == shard')
# The binary would run every test if it were given no name. The line is
# libtest's, which builds counts: a filtered run whose logs count no tests
# passes there, as one that may have run a test.
if [ -z "$tests" ]; then
    echo "running 0 tests"
    exit 0
fi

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

# Each test opens its own copy of a library in a temporary folder. On a disk,
# SQLite syncs each commit and reads the copy's pages back. No test cuts the
# power, so on Linux the folders are in memory, where neither waits for a disk.
# The memory outlasts the run, so the script removes the folders when the run
# ends or is stopped.
if [ "$(uname)" = Linux ]; then
    TMPDIR=$(mktemp -d /dev/shm/rust-test.XXXXXX)
    export TMPDIR
    trap 'rm -rf "$TMPDIR"' EXIT
fi

# A test's name has no space, so each word of the list is one name.
# shellcheck disable=SC2086
"$binary" --exact "$@" $tests &
run=$!
trap 'kill "$run"; wait "$run"' TERM
wait "$run"
