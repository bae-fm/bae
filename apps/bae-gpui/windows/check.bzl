"""Compile the GPUI program for Windows without a Windows linker or SDK."""

_PLATFORM = "//command_line_option:platforms"
_CONFIG = "//bazel/config:bridge"
_METADATA = "@rules_rust//rust/settings:always_enable_metadata_output_groups"

def _windows_impl(settings, attr):
    return {
        _PLATFORM: ["//bazel/platforms:windows_gnu_x86_64"],
        _CONFIG: attr.config,
        _METADATA: True,
    }

_windows = transition(
    implementation = _windows_impl,
    inputs = [],
    outputs = [_PLATFORM, _CONFIG, _METADATA],
)

def _metadata_impl(ctx):
    program = ctx.attr.program[0]
    return [DefaultInfo(files = program[OutputGroupInfo].build_metadata)]

windows_metadata = rule(
    implementation = _metadata_impl,
    attrs = {
        "program": attr.label(mandatory = True, cfg = _windows),
        "config": attr.string(default = "gpui_windows"),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
