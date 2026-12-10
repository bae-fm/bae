#!/bin/sh
# Names each shot that the harnesses declare with no board (`builds shots
# lint`). builds reads the declared shots and the boards from the checkout's
# git, so this runs the installed builds in the checkout that the runfiles link
# to, on this Mac and with no cached result (scripts/BUILD.bazel).
set -eu
checkout=$(dirname "$(readlink -f .app-build)")
cd "$checkout"
exec "$HOME/.local/bin/builds" shots lint
