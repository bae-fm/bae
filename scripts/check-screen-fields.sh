#!/usr/bin/env bash
# Checks one app's build against screen-fields.toml (check-screen-fields.py),
# after the build that wrote what this reads: the field list the bridge build
# writes beside the app's bindings, and the dependency files of the app's Swift
# sources or its compiled classes.
#
#   scripts/check-screen-fields.sh mac      after bae-macos/test.sh --build-only
#   scripts/check-screen-fields.sh ios      after bae-ios/test.sh --build-only
#   scripts/check-screen-fields.sh android [full|baeium]
#                                           after the edition's Kotlin compile
set -euo pipefail

cd "$(dirname "$0")/.."
PYTHON="$(./bae-bridge/find-python.sh)"

case "${1:-}" in
mac)
    source scripts/xcode-trees.sh
    "$PYTHON" scripts/check-screen-fields.py mac \
        --fields bae-bridge/swift-bindings-macos/screen-fields.json \
        --tree "$XCODE_MACOS_UNSIGNED_TREE" \
        --bindings-module BaeBridge \
        --sources bae-macos/bae/Modules \
            BaeKit/Sources/BaeKit \
            BaeKit/Sources/BaeKitConcurrency \
            BaeKit/Sources/BaeKitStore \
            BaeKit/Sources/BaeKitServices \
            BaeKit/Sources/BaeKitViews
    ;;
ios)
    source scripts/xcode-trees.sh
    "$PYTHON" scripts/check-screen-fields.py ios \
        --fields bae-bridge/swift-bindings-ios/screen-fields.json \
        --tree "$XCODE_IOS_TREE" \
        --bindings-module BaeBridge \
        --sources bae-ios/bae/bae \
            BaeKit/Sources/BaeKit \
            BaeKit/Sources/BaeKitConcurrency \
            BaeKit/Sources/BaeKitStore \
            BaeKit/Sources/BaeKitServices \
            BaeKit/Sources/BaeKitViews
    ;;
android)
    edition="${2:-full}"
    classes=()
    for module in app fastvalues screensubscription; do
        classes+=("bae-android/$module/build/tmp/kotlin-classes/${edition}Debug")
    done
    "$PYTHON" scripts/check-screen-fields.py android \
        --fields "bae-bridge/kotlin-bindings-$edition/screen-fields.json" \
        --classes "${classes[@]}"
    ;;
*)
    echo "usage: $0 mac|ios|android [full|baeium]" >&2
    exit 2
    ;;
esac
