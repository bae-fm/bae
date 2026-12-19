#!/bin/bash
# Xcode can fail to launch, and the Mac runner exits before its post_action
# when a filter matches no tests. Run the reporter after the runner itself
# so Bazel gets the status and log in the same display or simulator action.
set -eu
runner="$TEST_TMPDIR/apple_runner.sh"
cat >"$runner" <<'APPLE_RUNNER_END'
# APPLE_RUNNER
APPLE_RUNNER_END

export TEST_LOG_FILE="$TEST_TMPDIR/apple_runner.log"
export TEST_XCRESULT_BUNDLE_PATH="$TEST_UNDECLARED_OUTPUTS_DIR/tests.xcresult"
export TEST_TARGET_FILTER="%(test_filter)s"
export CREATE_XCRESULT_BUNDLE=1 KEEP_XCRESULT_ON_SUCCESS=1
# A test that shows windows draws them on the virtual display that builds
# leases to its action and names in BUILDS_DISPLAY (`builds help`,
# NATIVELINK). xcodebuild passes each TEST_RUNNER_ variable to the test host
# without the prefix.
if [[ -n "${BUILDS_DISPLAY:-}" ]]; then
    export TEST_RUNNER_BUILDS_DISPLAY="$BUILDS_DISPLAY"
fi
# A test that Bazel runs in shards reads its shard from Bazel's variables, and
# touches the shard status file to say that it runs its shard's part alone,
# such as the shots test (ShotPart in the shots harness).
for name in TEST_TOTAL_SHARDS TEST_SHARD_INDEX TEST_SHARD_STATUS_FILE; do
    if [[ -n "${!name:-}" ]]; then
        export "TEST_RUNNER_$name=${!name}"
    fi
done
set -o pipefail

# A Mac test launches its test host from the Mac's test-host folder, which the
# step before the runner places it in (apple_test_host.py). Another test runs
# the runner alone.
place_test_host=(
# PLACE_TEST_HOST
)

# When a run reaches its time limit, its executor sends SIGTERM to each of its
# process groups, and SIGKILL once its grace period ends. Xcode cancels a run
# on SIGINT and then writes its result bundle, which took it about 40 seconds
# in a Mac run. So the runner and Xcode ignore SIGTERM, and this script answers
# it with SIGINT to the pipeline's process group, which job control gives the
# pipeline, waits for the pipeline, and reports the cases that finished.
stopped=0
trap 'stopped=1' TERM
set -m
(
    trap '' TERM
    ${place_test_host[@]+"${place_test_host[@]}"} /bin/bash "$runner" "$@" 2>&1 |
        tee -i "$TEST_LOG_FILE"
) &
pipeline=$!
set +m
# A second SIGINT would end the focus script's wait for Xcode, so this script
# sends one and ignores later SIGTERMs, as the reporter then does too.
interrupt() {
    stopped=1
    trap '' TERM
    kill -INT -- "-$pipeline" 2>/dev/null || true
}
trap interrupt TERM
if ((stopped)); then
    interrupt
fi
# A trapped signal ends a wait before the pipeline ends.
while
    status=0
    wait "$pipeline" || status=$?
    ((stopped)) && kill -0 "$pipeline" 2>/dev/null
do :; done
export TEST_EXIT_CODE=$status TEST_STOPPED=$stopped
exec python3 apps/BaeKit/AppleTestRunner/apple_test_results.py
