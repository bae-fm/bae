#!/bin/sh
# check-rustfmt.sh <rustfmt>
#
# Fails on a Rust file that rustfmt would change, of every Rust file of the
# tree: a Bazel test's runfiles, which hold exactly the check's inputs.
set -eu
find -L . -name '*.rs' -type f -print0 | xargs -0 "$1" --check --config-path rustfmt.toml
