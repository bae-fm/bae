"""The motion recorder's lints, which `--config=check` runs.

The recorder's code compiles under the motion bridge alone, where its crates
have the `recorder` feature, and `bazel test --config=check //...` builds them
under another bridge. The rule here sets the motion bridge and gives the lint
outputs of the programs it names.

The transition sets the bridge and leaves the optimization settings of
`--config=gpui_motion` (.bazelrc) out: the lints read neither, debug assertions
are on in `dbg` without them, and each would run steps of the check's own build
a second time."""

load("@coven//tools/typed-lints:aspect.bzl", "typed_lints_aspect")

def _motion_bridge_impl(_settings, _attr):
    return {"//bazel/config:bridge": "gpui_motion_linux"}

_motion_bridge = transition(
    implementation = _motion_bridge_impl,
    inputs = [],
    outputs = ["//bazel/config:bridge"],
)

def _motion_recorder_checks_impl(ctx):
    # rustfmt reads the same files under each bridge, so the check of the
    # crate's own targets covers it.
    return [OutputGroupInfo(clippy_checks = depset(transitive = [
        program[OutputGroupInfo].clippy_checks
        for program in ctx.attr.programs
    ]))]

# The check config asks for this output group, so another build runs no lint.
motion_recorder_checks = rule(
    implementation = _motion_recorder_checks_impl,
    attrs = {
        "programs": attr.label_list(
            aspects = [typed_lints_aspect],
            cfg = _motion_bridge,
            mandatory = True,
        ),
    },
)
