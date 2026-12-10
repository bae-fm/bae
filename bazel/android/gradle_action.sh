#!/bin/bash
# Runs Gradle for a gradle_build action (gradle.bzl):
#   gradle_action.sh <stage list> <output list> <JAVA_HOME> <ANDROID_HOME>
#                    <gradle> <Gradle home> <cores> <Gradle arguments>...
# The stage list's lines are "<input path>\t<path in the checkout>", and the
# output list's "<path in the checkout>\t<output path>". In an argument,
# @WORK@ is the folder Gradle builds in and @EXECROOT@ the action's folder.
set -euo pipefail

stage=$1 outputs=$2 java_home=$3 android_home=$4 gradle=$5 gradle_home=$6 cores=$7
shift 7

execroot=$PWD
work=$(mktemp -d "${TMPDIR:-/tmp}/gradle-build.XXXXXX")
trap 'rm -rf "$work"' EXIT

while IFS=$'\t' read -r from to; do
    [[ -n "$from" ]] || continue
    mkdir -p "$work/$(dirname "$to")"
    if [[ -d "$from" ]]; then
        cp -RL "$from/." "$work/$to"
    else
        cp -L "$from" "$work/$to"
    fi
done <"$stage"
chmod -R u+w "$work"

mkdir -p "$gradle_home"
export JAVA_HOME="$execroot/$java_home"
export ANDROID_HOME="$execroot/$android_home"
unset ANDROID_SDK_ROOT
# AGP's own folder (analytics, the generated debug keystore), apart from the
# person's ~/.android.
export ANDROID_USER_HOME="$work/.android-user-home"
export GRADLE_USER_HOME="$gradle_home"
# A JVM sizes its compiler, collector and worker threads by the Mac's cores.
# Gradle's client and daemon both read this, so each counts the action's cores.
export JAVA_TOOL_OPTIONS="-XX:ActiveProcessorCount=$cores"

arguments=()
for argument in "$@"; do
    argument="${argument//@WORK@/$work}"
    arguments+=("${argument//@EXECROOT@/$execroot}")
done

"$execroot/$gradle" \
    --project-dir "$work/bae-android" \
    --project-cache-dir "$work/.gradle-project" \
    --no-daemon \
    --no-configuration-cache \
    --no-watch-fs \
    --max-workers="$cores" \
    --console=plain \
    --warning-mode=summary \
    -Pkotlin.compiler.execution.strategy=in-process \
    "${arguments[@]}"

while IFS=$'\t' read -r from to; do
    [[ -n "$from" ]] || continue
    if [[ -d "$work/$from" ]]; then
        mkdir -p "$execroot/$to"
        cp -R "$work/$from/." "$execroot/$to"
    else
        cp "$work/$from" "$execroot/$to"
    fi
done <"$outputs"
