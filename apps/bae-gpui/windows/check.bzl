"""Compile the GPUI program for Windows without a Windows linker or SDK."""

_PLATFORM = "//command_line_option:platforms"
_CONFIG = "//bazel/config:bridge"
_METADATA = "@rules_rust//rust/settings:always_enable_metadata_output_groups"
_EXTRA_RUSTC_FLAG = "@rules_rust//rust/settings:extra_rustc_flag"

def _windows_impl(settings, attr):
    flags = settings[_EXTRA_RUSTC_FLAG]
    if not attr.debug_assertions:
        # bae's crates, as a release build compiles them. The third-party
        # crates keep the per-crate flag of bazel/shared.bazelrc, which wins.
        flags = flags + ["-Cdebug-assertions=off"]
    return {
        _PLATFORM: ["//bazel/platforms:windows_gnu_x86_64"],
        _CONFIG: attr.config,
        _METADATA: True,
        _EXTRA_RUSTC_FLAG: flags,
    }

_windows = transition(
    implementation = _windows_impl,
    inputs = [_EXTRA_RUSTC_FLAG],
    outputs = [_PLATFORM, _CONFIG, _METADATA, _EXTRA_RUSTC_FLAG],
)

def _metadata_impl(ctx):
    program = ctx.attr.program[0]
    return [DefaultInfo(files = program[OutputGroupInfo].build_metadata)]

windows_metadata = rule(
    implementation = _metadata_impl,
    attrs = {
        "program": attr.label(mandatory = True, cfg = _windows),
        "config": attr.string(default = "gpui_windows"),
        "debug_assertions": attr.bool(default = True),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
