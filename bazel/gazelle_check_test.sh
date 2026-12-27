#!/usr/bin/env bash
# gazelle_check_test.sh <gazelle_check.sh> <case>
#
# Runs gazelle_check.sh with a runner that this script writes in Gazelle's
# place, and checks the exit status and the message of one case.
set -euo pipefail

check="$PWD/$1"
runner="$TEST_TMPDIR/runner"
touch "$TEST_TMPDIR/BUILD.bazel"

# expect <exit status> <text that the output contains; empty: the check prints
# nothing>, with the runner's body on stdin.
expect() {
    { echo '#!/usr/bin/env bash' && cat; } >"$runner"
    chmod +x "$runner"
    local status=0 output
    output="$(cd "$TEST_TMPDIR" && "$check" "$runner" //:rewrite BUILD.bazel 2>&1)" || status=$?
    if [ "$status" -ne "$1" ] || [[ "$output" != *"$2"* ]] || [[ -z "$2" && -n "$output" ]]; then
        printf 'expected exit status %s and "%s"; the check exited with %s and printed:\n%s\n' \
            "$1" "$2" "$status" "$output" >&2
        exit 1
    fi
}

case "$2" in
current)
    expect 0 "" <<<'exit 0'
    ;;
stale)
    expect 1 "Gazelle's BUILD files are stale: run builds-next bazel run //:rewrite" <<'RUNNER'
printf -- '--- BUILD.bazel\n+++ BUILD.bazel\n'
exit 1
RUNNER
    ;;
runner_failed)
    expect 1 "Gazelle's runner failed with exit status 3 and printed no diff" <<'RUNNER'
echo "ERROR: cannot find a library" >&2
exit 3
RUNNER
    ;;
*)
    echo "no case $2" >&2
    exit 1
    ;;
esac
