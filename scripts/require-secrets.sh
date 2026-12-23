#!/usr/bin/env bash
# Fail when a secret that a release step reads is missing from the repo, and
# name each one that is. GitHub gives a step an empty value for such a secret.
# Usage: require-secrets.sh NAME...   (each the name of an environment variable)
set -euo pipefail

missing=0
for name in "$@"; do
    if [[ -z "${!name:-}" ]]; then
        echo "::error::This repo has no secret named $name, which this step needs. Add it under Settings > Secrets and variables > Actions." >&2
        missing=1
    fi
done
exit "$missing"
