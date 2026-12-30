#!/bin/bash
# restore-outputs.sh
#
# Puts the newest outputs that a check saved under the job's CACHE name
# (save-bazel-outputs) in RUNNER_TEMP/bazel-disk: those of this branch, or
# main's when the branch has none. Without them the job builds from nothing, so
# a failure here is a warning.
set -uo pipefail

name="bazel-$CACHE.tar.zst"
packed="$RUNNER_TEMP/$name"
outputs="$RUNNER_TEMP/bazel-disk"

newest() {
    BRANCH="$1" gh api "repos/$GITHUB_REPOSITORY/actions/artifacts?name=$name&per_page=100" --jq '
        [.artifacts[]
         | select(.expired | not)
         | select(.workflow_run.head_branch == env.BRANCH)
         | select(.workflow_run.head_repository_id == .workflow_run.repository_id)]
        | sort_by(.created_at) | last | .id // empty'
}

restore() {
    local id
    id="$(newest "$GITHUB_REF_NAME")" || return 1
    if [ -z "$id" ]; then id="$(newest main)" || return 1; fi
    if [ -z "$id" ]; then
        echo "No check has saved $name yet. This job builds from nothing."
        return 0
    fi
    echo "Restoring artifact $id."
    curl --fail --silent --show-error --location --retry 5 --output "$packed" \
        --header "Authorization: Bearer $GH_TOKEN" \
        "$GITHUB_API_URL/repos/$GITHUB_REPOSITORY/actions/artifacts/$id/zip" || return 1
    ls -l "$packed"
    mkdir -p "$outputs" && zstd --decompress --stdout "$packed" | (cd "$outputs" && tar -xf -) || return 1
}

# A check that ends deletes the outputs before its own, perhaps while this job
# downloads them. The next attempt finds the newer ones.
for attempt in 1 2 3; do
    if restore; then
        rm -f "$packed"
        exit 0
    fi
    echo "Attempt $attempt to restore $name failed."
    rm -rf "$packed" "$outputs"
    sleep 10
done
echo "::warning::This job could not restore the saved outputs $name, so it builds from nothing."
