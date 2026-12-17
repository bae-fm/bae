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
set -o pipefail
status=0
command=(/bin/bash "$runner" "$@")
if [[ -n "${BAE_HOSTED_APP:-}" ]]; then
    command=(python3 apps/BaeKit/AppleTestRunner/apple_test_focus.py "$BAE_HOSTED_APP" "${command[@]}")
fi
"${command[@]}" 2>&1 | tee -i "$TEST_LOG_FILE" || status=$?
export TEST_EXIT_CODE=$status
exec python3 apps/BaeKit/AppleTestRunner/apple_test_results.py
