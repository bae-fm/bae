#!/bin/bash
# with-copied-files.sh <test> <argument>...
#
# Runs a test over a copy of its files, as bae's own machines do. Bazel on this
# runner gives a test links to them, which some checks refuse or do not follow.
# Bazel starts it through --run_under.
set -euo pipefail

test="$1"
shift
files="$TEST_TMPDIR/copied.runfiles"
cp -cRL "$TEST_SRCDIR" "$files"
# Python finds its library beside the program that this link names, so the copy
# keeps the link.
find "$TEST_SRCDIR" -path '*.venv/bin/*' -type l | while read -r link; do
    target="$(readlink "$link")"
    while [[ "$target" == /* && -L "$target" ]]; do target="$(readlink "$target")"; done
    copy="$files/${link#"$TEST_SRCDIR"/}"
    if [[ "$target" != /* && -e "$(dirname "$copy")/$target" ]]; then
        ln -sf "$target" "$copy"
    fi
done
export TEST_SRCDIR="$files" RUNFILES_DIR="$files" JAVA_RUNFILES="$files" PYTHON_RUNFILES="$files"
unset RUNFILES_MANIFEST_FILE
cd "$files/$TEST_WORKSPACE"
exec "./$test" "$@"
