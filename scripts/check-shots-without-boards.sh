#!/bin/sh
# Names each shot that the harnesses declare with no board (`shots-checker
# lint`). The checker reads the declared shots and the boards from the
# checkout's git, so this runs in the checkout that the runfiles link to, on
# this Mac and with no cached result (scripts/BUILD.bazel). It runs the
# installed shots-checker, or builds-next on a Mac that has none.
set -eu
checkout=$(dirname "$(readlink -f .shots)")
cd "$checkout"
if [ -x "$HOME/.local/bin/shots-checker" ]; then
  exec "$HOME/.local/bin/shots-checker" lint
fi
exec "$HOME/.local/bin/builds-next" shots lint
