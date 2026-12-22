"""The exec properties the shots tests ask of the worker that runs them, so
that a shots run draws its pictures in one environment (bazel/shots.bzl).

`builds shots take` and CI's runs give each platform's in
BUILDS_SHOTS_PROPERTIES_<PLATFORM> (`_MAC`, `_IOS`, `_ANDROID`, `_GPUI`) with
`--repo_env`, as `name=value` pairs joined with commas, such as a Mac's macOS
and Xcode builds, so one Bazel command can run the shots tests of every
platform. Without the variable, the platform's shots tests ask for none.
"""

_PLATFORMS = ["mac", "ios", "android", "gpui"]

def _shots_environment_impl(rctx):
    properties = {
        platform: dict([
            pair.split("=", 1)
            for pair in rctx.getenv("BUILDS_SHOTS_PROPERTIES_" + platform.upper(), "").split(",")
            if pair
        ])
        for platform in _PLATFORMS
    }
    rctx.file("BUILD.bazel", "")
    rctx.file("properties.bzl", "SHOTS_PROPERTIES = %s\n" % repr(properties))

shots_environment = repository_rule(implementation = _shots_environment_impl)
