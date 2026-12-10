#!/bin/sh
# report.sh <report> <tool> <argument>...
#
# Runs the tool and writes an empty report when it passes, or its output, and
# its exit status when it printed nothing, when it fails (defs.bzl).
report=$1
shift
if "$@" >"$report.out" 2>&1; then
    : >"$report"
else
    status=$?
    mv "$report.out" "$report"
    [ -s "$report" ] || echo "$*: exited with $status" >"$report"
fi
rm -f "$report.out"
