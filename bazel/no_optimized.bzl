"""Fails `--config=check` on a target that depends on one built optimized.

CI's run on main is `bazel test --config=check //...`. A target there that
depends on an optimized app, directly or through a transition, makes each run
compile that app, which no test uses. Such a target takes the `manual` tag, and
the command that wants it names it. The check reads bae's own targets: another
repo's flags and toolchains keep their own settings. The exec configuration's
tools are optimized by design and pass.
"""

def _no_optimized_impl(target, ctx):
    if (target.label.workspace_name == "" and
        ctx.var["COMPILATION_MODE"] == "opt" and
        "-exec" not in ctx.bin_dir.path):
        fail(
            "%s is built optimized under --config=check. Tag the target that " % target.label +
            "depends on the optimized build `manual`.",
        )
    return []

no_optimized_aspect = aspect(
    implementation = _no_optimized_impl,
    attr_aspects = ["*"],
)
