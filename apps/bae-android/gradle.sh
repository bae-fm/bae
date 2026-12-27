#!/usr/bin/env bash
# Runs ./gradlew in bae-android with the toolchain toolchain.sh finds, so the
# lookup of the SDK and JDK is in one place: `apps/bae-android/gradle.sh <gradle
# arguments>`.
set -euo pipefail

cd "$(dirname "$0")"
# shellcheck source=toolchain.sh
source toolchain.sh
# .gradle, Gradle's project cache folder, can be a link into the build volume.
# Reached through such a link, Gradle took every task's outputs for files it had
# not written and deleted them at the start of each build, so no task was ever up
# to date (Gradle 8.10.2); named by its real path, the folder keeps a warm
# build's tasks up to date.
mkdir -p .gradle
PROJECT_CACHE="$(cd .gradle && pwd -P)"
exec ./gradlew --project-cache-dir "$PROJECT_CACHE" "$@"
