#!/bin/sh
# check-actionlint.sh <actionlint> <shellcheck>
#
# actionlint over the workflows, with shellcheck over their shell steps.
# actionlint finds the workflows through the checkout's git folder, which the
# test's runfiles lack, so this names its configuration and the workflows.
set -eu
exec "$1" -config-file .github/actionlint.yaml -shellcheck="$2" .github/workflows/*.yml
