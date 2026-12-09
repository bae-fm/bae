#!/usr/bin/env bash
# Source this for `token`, which runs a helper program (one that is no compile,
# test process or Gradle task, which take their tokens another way) while it
# holds a core token of the build's pool: `token <command> [<args>...]`. On a
# machine with the `builds` tool it runs `builds token -- <command>`, which
# asks the token pool for a token of the job whose pipe BUILDS_TOKENS names, or
# takes none when the variable is unset. Without the tool (CI, another machine)
# it runs the command.
token() {
    local builds="$HOME/.local/bin/builds"
    if [[ -x "$builds" ]]; then
        "$builds" token -- "$@"
    else
        "$@"
    fi
}
