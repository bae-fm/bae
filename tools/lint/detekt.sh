#!/bin/sh
# detekt.sh <java> <detekt jar> <android.jar> <file>...
#
# Runs detekt's two passes over the Kotlin files: the default-config rules
# with apps/bae-android/detekt.yml, then the type-resolved rules with
# apps/bae-android/detekt-type-resolved.yml against the app's compileSdk platform
# (apps/bae-android/gradle.properties).
set -eu
java=$1
jar=$2
platform=$3
shift 3
input=$(printf '%s,' "$@")
input=${input%,}
"$java" -jar "$jar" --input "$input" \
    --config apps/bae-android/detekt.yml \
    --build-upon-default-config
"$java" -jar "$jar" --input "$input" \
    --config apps/bae-android/detekt-type-resolved.yml \
    --classpath "$platform" \
    --jvm-target 17
