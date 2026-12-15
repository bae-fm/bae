"""The tests and programs that only a Mac runs, such as a check whose tool is a Mac binary.

A test build may name Linux as its target platform and put it first among the
execution platforms (.bazelrc, `box`). `mac_sh_test` targets the Mac and runs its
test step on a Mac. It keeps the command's bridge setting so the app checks
reuse the Swift modules that the Mac app and test bundles compile. The command's
execution platform order still applies to the test's build tools. A script in
another language runs through it, since no transition reaches all of a
`py_test`.
"""

load("@rules_shell//shell:sh_binary.bzl", "sh_binary")
load("@rules_shell//shell:sh_test.bzl", "sh_test")
load("@with_cfg.bzl", "with_cfg")

_mac_sh_test, _mac_sh_test_internal = with_cfg(sh_test).set(
    "platforms",
    [Label("@bazel_tools//tools:host_platform")],
).build()

# The test step alone: a constraint on the whole target would also choose where
# its other steps run.
_ON_A_MAC = {"test": [Label("@platforms//os:macos")]}

def mac_sh_test(name, **kwargs):
    _mac_sh_test(name = name, exec_group_compatible_with = _ON_A_MAC, **kwargs)

def _mac_test_tool_impl(ctx):
    return [DefaultInfo(
        files = depset([ctx.executable.tool]),
        runfiles = ctx.attr.tool[DefaultInfo].default_runfiles,
    )]

mac_test_tool = rule(
    doc = "Makes a build tool available in a Mac test's runfiles.",
    implementation = _mac_test_tool_impl,
    attrs = {"tool": attr.label(cfg = config.exec("mac"), executable = True, mandatory = True)},
    exec_groups = {"mac": exec_group(exec_compatible_with = ["@platforms//os:macos"])},
)

# A program that `bazel run` starts on this Mac, such as the formatter, with the
# Mac's Rust toolchain for the cargo and rustc it calls. Every command takes the
# box's config (.bazelrc), so the program says itself that it builds for the Mac,
# and a run shares Bazel's analysis with the checks and tests around it.
# Put the Mac execution platform first for its tools too: multirun takes its
# Python runner in the exec configuration and calls it on this Mac.
_mac_sh_binary, _mac_sh_binary_internal = with_cfg(sh_binary).set(
    "platforms",
    [Label("@bazel_tools//tools:host_platform")],
).set(
    "extra_execution_platforms",
    [Label("@bazel_tools//tools:host_platform")],
).set(Label("//bazel/config:bridge"), "dev").set(Label("//bazel/rust:rust_exec"), "macos").build()

def mac_sh_binary(name, **kwargs):
    _mac_sh_binary(name = name, **kwargs)
