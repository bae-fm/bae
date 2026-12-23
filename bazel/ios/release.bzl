"""The iPhone app as the release ships it: for a device, in the release's
compiler settings (bazel/release.bzl), as an unsigned .ipa with its dSYM."""

load("@rules_apple//apple:providers.bzl", "AppleBundleInfo")
load("//bazel:release.bzl", "RELEASE_INPUTS", "RELEASE_OUTPUTS", "release_settings")

_CPUS = "//command_line_option:ios_multi_cpus"

def _release_transition_impl(settings, _attr):
    return release_settings(settings) | {_CPUS: ["arm64"]}

_release_transition = transition(
    implementation = _release_transition_impl,
    inputs = RELEASE_INPUTS,
    outputs = RELEASE_OUTPUTS + [_CPUS],
)

def _ios_release_app_impl(ctx):
    app = ctx.attr.app[0]
    return [
        app[AppleBundleInfo],
        app[OutputGroupInfo],
        DefaultInfo(files = depset([f for f in app[DefaultInfo].files.to_list() if f.extension == "ipa"])),
    ]

ios_release_app = rule(
    doc = """The iPhone app `app` built as the release ships it: its .ipa is
this target's one file, and its dSYM is in the `dsyms` output group.""",
    implementation = _ios_release_app_impl,
    attrs = {
        "app": attr.label(
            mandatory = True,
            providers = [AppleBundleInfo],
            cfg = _release_transition,
        ),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
