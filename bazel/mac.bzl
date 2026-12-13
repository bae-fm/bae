"""The tests and programs that only a Mac runs, such as a check whose tool is a Mac binary.

A test build may name Linux as its target platform and put it first among the
execution platforms (.bazelrc, `box`). `mac_sh_test` builds its test as a build
without that config does, for the Mac with the Mac's crates
(`//bazel/config:bridge`), and constrains its test step to macOS, so that the
test runs there with the Mac's tools. The box's platform stays first among the
execution platforms, so the tools under the test compile in the configuration
that every other build uses, and share its cache. A script in another language
runs through it, since no transition reaches all of a `py_test`.
"""

load("@rules_shell//shell:sh_binary.bzl", "sh_binary")
load("@rules_shell//shell:sh_test.bzl", "sh_test")
load("@with_cfg.bzl", "with_cfg")

def _for_the_mac():
    builder = with_cfg(sh_test)
    builder.set("platforms", [Label("@bazel_tools//tools:host_platform")])
    builder.set(Label("//bazel/config:bridge"), "dev")
    return builder

_mac_sh_test, _mac_sh_test_internal = _for_the_mac().build()

_mac_toolchain_sh_test, _mac_toolchain_sh_test_internal = _for_the_mac().set(Label("//bazel/rust:rust_exec"), "macos").build()

# The test step alone: a constraint on the whole target would also choose where
# its other steps run.
_ON_A_MAC = {"test": [Label("@platforms//os:macos")]}

def mac_sh_test(name, **kwargs):
    _mac_sh_test(name = name, exec_group_compatible_with = _ON_A_MAC, **kwargs)

# The same, for a test whose own run calls cargo or rustc: its Rust toolchain
# is the Mac's too, so the tools under it compile apart from other builds'. Every
# other Mac test compiles its Rust where a build does.
def mac_toolchain_sh_test(name, **kwargs):
    _mac_toolchain_sh_test(name = name, exec_group_compatible_with = _ON_A_MAC, **kwargs)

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
