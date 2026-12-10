"""The bridge built for one platform, in that build's configuration.

A bridge build is one bridge script's cargo command (tools/bazel-gen/gen.py's
CONFIGS): bridge_library builds the bridge's library for the platform, with
//bazel/config:bridge set to the configuration whose features and
dependencies the crates select.
"""

load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")

def _bridge_transition_impl(settings, attr):
    out = {
        "//bazel/config:bridge": attr.config,
        "//command_line_option:platforms": settings["//command_line_option:platforms"],
        "//command_line_option:ios_minimum_os": settings["//command_line_option:ios_minimum_os"],
    }
    if attr.platform:
        out["//command_line_option:platforms"] = [str(attr.platform)]
    if attr.ios_minimum_os:
        out["//command_line_option:ios_minimum_os"] = attr.ios_minimum_os
    return out

_bridge_transition = transition(
    implementation = _bridge_transition_impl,
    inputs = [
        "//command_line_option:platforms",
        "//command_line_option:ios_minimum_os",
    ],
    outputs = [
        "//bazel/config:bridge",
        "//command_line_option:platforms",
        "//command_line_option:ios_minimum_os",
    ],
)

def _bridge_library_impl(ctx):
    actual = ctx.attr.library[0] if type(ctx.attr.library) == "list" else ctx.attr.library
    providers = [DefaultInfo(files = actual[DefaultInfo].files)]
    if CcInfo in actual:
        providers.append(actual[CcInfo])
    return providers

bridge_library = rule(
    implementation = _bridge_library_impl,
    doc = "The bridge library `library`, built for `platform` in the bridge configuration `config`.",
    attrs = {
        "config": attr.string(mandatory = True),
        "ios_minimum_os": attr.string(),
        "library": attr.label(mandatory = True, cfg = _bridge_transition),
        "platform": attr.label(),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
