#!/usr/bin/env bash
# Checks one app's build against screen-fields.toml (check-screen-fields.py),
# after the build that wrote what this reads: the field list the bridge build
# writes beside the app's bindings, and the dependency files of the app's Swift
# sources or its compiled classes.
#
#   scripts/check-screen-fields.sh ios      after an xcodebuild build with XCODE_IOS_ARGS
#   scripts/check-screen-fields.sh android [full|baeium]
#                                           after the edition's Kotlin compile
set -euo pipefail

cd "$(dirname "$0")/.."
PYTHON="$(./bae-bridge/find-python.sh)"

case "${1:-}" in
ios)
    source scripts/xcode-trees.sh
    "$PYTHON" scripts/check-screen-fields.py ios \
        --fields bae-bridge/swift-bindings-ios/screen-fields.json \
        --tree "$XCODE_IOS_TREE" \
        --bindings-module BaeBridge \
        --sources apps/bae-ios/bae/bae \
            apps/BaeKit/Sources/BaeKit \
            apps/BaeKit/Sources/BaeKitConcurrency \
            apps/BaeKit/Sources/BaeKitStore \
            apps/BaeKit/Sources/BaeKitServices \
            apps/BaeKit/Sources/BaeKitViews
    ;;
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
    echo "Usage: $0 ios|android [full|baeium]" >&2
    exit 2
    ;;
esac
