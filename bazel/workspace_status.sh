#!/bin/sh
# Bazel's workspace status for a release build (`--workspace_status_command`):
# each stamp that the environment sets, as `STABLE_NAME value`. GitHub's release
# workflows set them from their secrets and the checkout. Bazel writes the names
# that start with STABLE_ to the status file that a build reads again when one
# of them changes.
for name in BAE_VERSION BAE_VERSION_CODE BAE_R8_MAPPING_ID BAE_GIT_COMMIT BAE_COVEN_REV BAE_ENVIRONMENT \
    BAE_DATADOG_SITE BAE_DATADOG_CLIENT_TOKEN BAE_SENTRY_DSN BAE_UPDATE_PUBLIC_KEY \
    BAE_OAUTH_CONFIG; do
    eval "value=\${$name-}"
    if [ -n "$value" ]; then
        echo "STABLE_$name $value"
    fi
done
