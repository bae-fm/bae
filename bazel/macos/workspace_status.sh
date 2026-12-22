#!/bin/sh
# Bazel's workspace status for a release build (`--workspace_status_command`):
# each stamp that the environment sets, as `NAME value` (stamp_info_plist.py).
# GitHub's release workflow sets them from its secrets and the checkout.
for name in BAE_VERSION BAE_GIT_COMMIT BAE_COVEN_REV BAE_ENVIRONMENT BAE_DATADOG_SITE \
    BAE_DATADOG_CLIENT_TOKEN BAE_SENTRY_DSN BAE_UPDATE_PUBLIC_KEY; do
    eval "value=\${$name-}"
    if [ -n "$value" ]; then
        echo "$name $value"
    fi
done
