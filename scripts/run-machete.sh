#!/bin/sh
# run-machete.sh <cargo-machete> <crate>
#
# Runs cargo-machete on a copy of the crate's files. Bazel may give a test
# links to its files, and cargo-machete skips a link, so it would report each
# dependency of the crate as unused.
set -eu
machete="$PWD/$1"
crate="$2"
mkdir -p "$TEST_TMPDIR/$(dirname "$crate")"
cp -L Cargo.toml "$TEST_TMPDIR/Cargo.toml"
cp -RL "$crate" "$TEST_TMPDIR/$crate"
cd "$TEST_TMPDIR"
exec "$machete" "$crate"
