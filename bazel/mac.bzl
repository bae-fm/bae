"""The tests that only a Mac runs, such as a check whose tool is a Mac binary.

A test build may name Linux as its target platform and put it first among the
execution platforms (.bazelrc, `box`). `mac_sh_test` builds its test as a build
without that config does: for the Mac, with the Mac's crates
(`//bazel/config:bridge`), and with the Mac first among the execution
platforms, so that the test runs there with the Mac's tools. A script in
another language runs through it, since no transition reaches all of a
`py_test`.
"""

load("@rules_shell//shell:sh_test.bzl", "sh_test")
load("@with_cfg.bzl", "with_cfg")

def _for_the_mac():
    builder = with_cfg(sh_test)
    builder.set("platforms", [Label("@bazel_tools//tools:host_platform")])
    builder.set("extra_execution_platforms", [])
    builder.set(Label("//bazel/config:bridge"), "dev")
    return builder

mac_sh_test, _mac_sh_test_internal = _for_the_mac().build()

# The same, for a test whose own run calls cargo or rustc: its Rust toolchain
# is the Mac's too. Every other Mac test compiles its Rust where a build does.
mac_toolchain_sh_test, _mac_toolchain_sh_test_internal = _for_the_mac().set(Label("//bazel/rust:rust_exec"), "macos").build()
