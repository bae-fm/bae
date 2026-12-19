"""The Mac's local release: a dev app, optimized, for a developer's own Mac.

A local release is a dev build (spec Appendix C), so it accepts `--dev-reset`
and starts no updater. The rule here sets its compiler settings on the whole
graph of its app with a transition, so that a build of the target takes no
flag.
"""

load("@rules_apple//apple:providers.bzl", "AppleBundleInfo")

_LTO = "@rules_rust//rust/settings:lto"
_CODEGEN_UNITS = "@rules_rust//rust/settings:codegen_units"
_PER_CRATE_FLAGS = "@rules_rust//rust/settings:per_crate_rustc_flag"

# The per-crate flag of a development build that turns debug assertions on in
# the third-party crates. An optimized build has none in any crate.
_DEBUG_ASSERTIONS = "@-Cdebug-assertions=on"

def _local_release_transition_impl(settings, _attr):
    return {
        "//command_line_option:compilation_mode": "opt",
        # Thin LTO and many codegen units let rustc use every core. The
        # shipped release takes fat LTO and one codegen unit (release.bzl),
        # which compile for 15 to 20 minutes.
        _CODEGEN_UNITS: 64,
        _LTO: "thin",
        _PER_CRATE_FLAGS: [
            flag
            for flag in settings[_PER_CRATE_FLAGS]
            if not flag.endswith(_DEBUG_ASSERTIONS)
        ],
    }

_local_release_transition = transition(
    implementation = _local_release_transition_impl,
    inputs = [_PER_CRATE_FLAGS],
    outputs = [
        "//command_line_option:compilation_mode",
        _CODEGEN_UNITS,
        _LTO,
        _PER_CRATE_FLAGS,
    ],
)

def _local_release_app_impl(ctx):
    app = ctx.attr.app[0]
    return [
        app[AppleBundleInfo],
        DefaultInfo(files = depset([f for f in app[DefaultInfo].files.to_list() if f.extension == "zip"])),
    ]

local_release_app = rule(
    doc = """The Mac app `app` built as a local release: its archive is this
target's one file.""",
    implementation = _local_release_app_impl,
    attrs = {
        "app": attr.label(
            mandatory = True,
            providers = [AppleBundleInfo],
            cfg = _local_release_transition,
        ),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
