#!/bin/sh
# Runs cargo with these arguments. Off CI (no `CI` variable), Bazel builds,
# tests and lints bae, so this refuses cargo's build, test, check, clippy,
# doc, run, bench and nextest and names the Bazel command; cargo's other
# subcommands (update, metadata, tree and the like) run as they are.

# BUILDS_CARGO_BEFORE names a program of the checkout, and its arguments, to
# run in the checkout before cargo (tools/typed-lints/clippy.sh, on CI).
if [ -z "${CI-}" ]; then
    for argument in "$@"; do
        case "$argument" in
        -* | +*) continue ;;
        build | b | test | t | check | c | clippy | doc | d | run | r | bench | nextest)
            echo "scripts/cargo.sh: Bazel builds and tests bae: run \`builds bazel build|test|run <target>\`, or \`builds bazel test --config=check\` for the lints, instead of cargo $argument" >&2
            exit 2
            ;;
        esac
        break
    done
fi
# shellcheck disable=SC2086
[ -z "${BUILDS_CARGO_BEFORE-}" ] || ${BUILDS_CARGO_BEFORE} || exit $?
exec cargo "$@"
