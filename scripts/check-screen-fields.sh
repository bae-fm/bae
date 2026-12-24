#!/usr/bin/env bash
# Checks the Android app's build against screen-fields.toml
# (check-screen-fields.py), after the build that wrote what this reads: the field
# list the bridge build writes beside the app's bindings, and its compiled
# classes.
#
#   scripts/check-screen-fields.sh android [full|baeium]
#                                           after the edition's Kotlin compile
set -euo pipefail

cd "$(dirname "$0")/.."
PYTHON="$(./bae-bridge/find-python.sh)"

case "${1:-}" in
android)
    edition="${2:-full}"
    classes=()
    for module in app fastvalues screensubscription; do
        classes+=("apps/bae-android/$module/build/tmp/kotlin-classes/${edition}Debug")
    done
    "$PYTHON" scripts/check-screen-fields.py android \
        --fields "bae-bridge/kotlin-bindings-$edition/screen-fields.json" \
        --classes "${classes[@]}"
    ;;
*)
    echo "Usage: $0 android [full|baeium]" >&2
    exit 2
    ;;
esac
