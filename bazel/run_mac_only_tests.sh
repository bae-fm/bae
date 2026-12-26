#!/bin/sh
# Runs the tests of a Rust test program built for a Mac that the same test
# target built for Linux lacks: the tests that compile for a Mac alone
# (bazel/mac.bzl, mac_only_test). The Linux program's tests run where it does,
# so none runs twice. --test_filter selects among them.
#
# Usage: run_mac_only_tests.sh PROGRAM LINUX_LIST
set -euf

program=$1
linux_list=$2
shift 2
. bazel/libtest_filter.sh

listed=$("$program" --list --format terse "$@")
tests=$(printf '%s\n' "$listed" | grep ': test$' | grep -vxF -f "$linux_list" | sed 's/: test$//')
if [ -z "$tests" ]; then
    echo "$program has no test that its Linux build lacks, of those the filter keeps" >&2
    exit 1
fi

# The listing applied the filters, so the run takes the names alone. A test's
# name has no space, so each word of the list is one name.
# shellcheck disable=SC2086
exec "$program" --exact $tests
