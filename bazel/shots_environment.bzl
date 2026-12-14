"""The exec properties the shots tests ask of the worker that runs them, so
that a shots run draws its pictures in one environment (bazel/shots.bzl).

`builds shots take` gives them in BUILDS_SHOTS_PROPERTIES with `--repo_env`,
as `name=value` pairs joined with commas, such as a Mac's macOS and Xcode
builds. Without the variable, the shots tests ask for none.
"""

def _shots_environment_impl(rctx):
    properties = dict([
        pair.split("=", 1)
        for pair in rctx.getenv("BUILDS_SHOTS_PROPERTIES", "").split(",")
        if pair
    ])
    rctx.file("BUILD.bazel", "")
    rctx.file("properties.bzl", "SHOTS_PROPERTIES = %s\n" % repr(properties))

shots_environment = repository_rule(implementation = _shots_environment_impl)
