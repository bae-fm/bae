"""A local release: a dev app, optimized, for a developer's own Mac.

A local release is a dev build (spec Appendix C), so it accepts `--dev-reset`
and starts no updater. It has no debug info, as every development build, and it
uploads no symbols, so its executable is stripped. A transition sets its
compiler and linker settings on the whole graph of its app, so that a build of
the target takes no flag. The Mac app's is here, and the GPUI app's
(//apps/bae-gpui/mac:app.bzl) sets the same.

The transition sets no LTO, so each crate's own compile optimizes it and
generates its code: the workers compile the crates side by side, and a change
recompiles the crates it reaches. The shipped release takes LTO and one
codegen unit (release.bzl), which optimize the whole graph in one action.
"""

load("@rules_apple//apple:providers.bzl", "AppleBundleInfo")
load(":development_flags.bzl", "EXTRA_RUSTC_ENV", "EXTRA_RUSTC_FLAG", "without_legacy_symbols")

_LINKOPT = "//command_line_option:linkopt"
_PER_CRATE_FLAGS = "@rules_rust//rust/settings:per_crate_rustc_flag"

# What `strip -S -x` takes out of the shipped release's executable
# (.github/workflows/release-macos.yml), the debug map and the local symbols,
# which the link here leaves out, before the app is signed.
_STRIP = ["-Wl,-S", "-Wl,-x"]

# The per-crate flag of a development build that turns debug assertions on in
# the third-party crates. An optimized build has none in any crate.
_DEBUG_ASSERTIONS = "@-Cdebug-assertions=on"

LOCAL_RELEASE_INPUTS = [EXTRA_RUSTC_ENV, EXTRA_RUSTC_FLAG, _LINKOPT, _PER_CRATE_FLAGS]
LOCAL_RELEASE_OUTPUTS = LOCAL_RELEASE_INPUTS + ["//command_line_option:compilation_mode"]

def local_release_settings(settings):
    """The settings a transition to a local release changes, from its `settings`."""
    return without_legacy_symbols(settings) | {
        "//command_line_option:compilation_mode": "opt",
        _LINKOPT: settings[_LINKOPT] + _STRIP,
        _PER_CRATE_FLAGS: [
            flag
            for flag in settings[_PER_CRATE_FLAGS]
            if not flag.endswith(_DEBUG_ASSERTIONS)
        ],
    }

def _local_release_transition_impl(settings, _attr):
    return local_release_settings(settings)

_local_release_transition = transition(
    implementation = _local_release_transition_impl,
    inputs = LOCAL_RELEASE_INPUTS,
    outputs = LOCAL_RELEASE_OUTPUTS,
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
