#!/bin/sh
# Runs cargo with these arguments. Off CI (no `CI` variable), Bazel builds,
# tests and lints bae, so this refuses cargo's build, test, check, clippy,
# doc, run, bench and nextest and names the Bazel command; cargo's other
# subcommands (update, metadata, tree and the like) run as they are.
if [ -z "${CI-}" ]; then
    for argument in "$@"; do
        case "$argument" in
        -* | +*) continue ;;
        build | b | test | t | check | c | clippy | doc | d | run | r | bench | nextest)
            echo "scripts/cargo.sh: Bazel builds and tests bae: run \`builds-next bazel build|test|run <target>\`, or \`builds-next bazel test --config=check\` for the lints, instead of cargo $argument" >&2
            exit 2
            ;;
        esac
        break
    done
fi
exec cargo "$@"
