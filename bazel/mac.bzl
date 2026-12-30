"""The tests and programs that only a Mac runs, such as a check whose tool is a Mac binary.

A test build may name Linux as its target platform and put it first among the
execution platforms (.bazelrc, `box`). `mac_sh_test` targets the Mac and runs its
test step on a Mac. It keeps the command's bridge setting so the app checks
reuse the Swift modules that the Mac app and test bundles compile. The command's
execution platform order still applies to the test's build tools. A script in
another language runs through it, since no transition reaches all of a
`py_test`.

`mac_only_test` runs on a Mac the Rust tests that a build for Linux does not
compile.
"""

load("@rules_shell//shell:sh_binary.bzl", "sh_binary")
load("@rules_shell//shell:sh_test.bzl", "sh_test")
load("@with_cfg.bzl", "with_cfg")
load("//bazel/bridge:defs.bzl", "mac_program_transition")

_mac_sh_test, _mac_sh_test_internal = with_cfg(sh_test).set(
    "platforms",
    [Label("@bazel_tools//tools:host_platform")],
).build()

# The test step alone: a constraint on the whole target would also choose where
# its other steps run.
_ON_A_MAC = {"test": [Label("@platforms//os:macos")]}

def mac_sh_test(name, tags = [], **kwargs):
    """A shell test that a Mac runs, tagged `mac`: a build on a Linux machine
    leaves it out by the tag, since no machine there can run it."""
    _mac_sh_test(name = name, exec_group_compatible_with = _ON_A_MAC, tags = tags + ["mac"], **kwargs)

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

# A program that `bazel run` starts on this Mac and that calls Rust's tools there
# with the Mac's Rust toolchain, such as the formatter, which calls rustfmt. The
# program says itself that it builds for this Mac with that toolchain, whatever
# config the command takes. Put the Mac execution platform first for its tools
# too: multirun takes its Python runner in the exec configuration and calls it
# on this Mac.
_mac_sh_binary, _mac_sh_binary_internal = with_cfg(sh_binary).set(
    "platforms",
    [Label("@bazel_tools//tools:host_platform")],
).set(
    "extra_execution_platforms",
    [Label("@bazel_tools//tools:host_platform")],
).set(Label("//bazel/config:bridge"), "dev").set(Label("//bazel/rust:rust_exec"), "macos").build()

def mac_sh_binary(name, **kwargs):
    _mac_sh_binary(name = name, **kwargs)

# An app that `bazel run` starts on this Mac and that calls no Rust tool itself,
# such as the GPUI app for hand testing. The `person-app` tag has
# `builds-next bazel` give its run the box config (.bazelrc), as it gives each
# build: a box compiles the Rust, a Mac links it and runs the build scripts that
# need Apple's tools, and the run has the steps of CI's build of the app, so the
# cache serves the outputs of one to the other. The app says itself that it
# builds for this Mac, since the box config builds for Linux, and with the
# options of the Mac app's bridge, so that the crates both use compile once.
def _mac_app_sh_binary_impl(ctx):
    return ctx.super()

_mac_app_sh_binary = rule(
    implementation = _mac_app_sh_binary_impl,
    cfg = mac_program_transition,
    parent = sh_binary,
)

def mac_app_sh_binary(name, tags = [], **kwargs):
    _mac_app_sh_binary(name = name, tags = ["person-app"] + tags, **kwargs)

# The test program of a rust_test.
def _program(target):
    [program] = [file for file in target[DefaultInfo].files.to_list() if file.basename == target.label.name]
    return program

def _mac_only_test_impl(ctx):
    linux = ctx.attr.linux_tests
    mac = ctx.attr.mac_tests[0]
    linux_list = ctx.actions.declare_file(ctx.label.name + ".linux-tests")
    ctx.actions.run_shell(
        outputs = [linux_list],
        inputs = [_program(linux)],
        tools = [linux[DefaultInfo].files_to_run],
        command = "\"$1\" --list --format terse > \"$2\"",
        arguments = [_program(linux).path, linux_list.path],
        exec_group = "list",
        mnemonic = "RustTestList",
    )
    program = _program(mac)
    launcher = ctx.actions.declare_file(ctx.label.name + ".sh")
    ctx.actions.write(
        output = launcher,
        content = "#!/bin/sh\nexec /bin/sh %s %s %s\n" % (ctx.file._runner.short_path, program.short_path, linux_list.short_path),
        is_executable = True,
    )
    return [
        DefaultInfo(
            executable = launcher,
            runfiles = ctx.runfiles(files = [program, linux_list, ctx.file._runner, ctx.file._filter]).merge(mac[DefaultInfo].default_runfiles),
        ),
        # What rust_test sets for a test it runs itself: the crate's folder,
        # which tests read their fixtures from.
        RunEnvironmentInfo(environment = dict(mac[RunEnvironmentInfo].environment, CARGO_MANIFEST_DIR = ctx.label.package)),
    ]

_mac_only_test = rule(
    implementation = _mac_only_test_impl,
    test = True,
    attrs = {
        "linux_tests": attr.label(mandatory = True),
        # The Mac app's configuration, so that the crates both use compile once.
        "mac_tests": attr.label(mandatory = True, cfg = mac_program_transition),
        "_filter": attr.label(default = "//bazel:libtest_filter.sh", allow_single_file = True),
        "_runner": attr.label(default = "//bazel:run_mac_only_tests.sh", allow_single_file = True),
    },
    # The Linux program lists its tests where it runs.
    exec_groups = {"list": exec_group(exec_compatible_with = ["@platforms//os:linux"])},
)

def mac_only_test(name, tests, tags = [], **kwargs):
    """Runs on a Mac the tests of a rust_test that compile for a Mac alone,
    tagged `mac`: those that the program built for the Mac has and the one built
    for Linux lacks. A build for another platform than Linux leaves the target
    out: its own `tests` has every test of its platform.

    Args:
        name: the test's name.
        tests: the rust_test.
        tags: the test's other tags.
        **kwargs: the test's other attributes.
    """
    _mac_only_test(
        name = name,
        linux_tests = tests,
        mac_tests = tests,
        size = "small",
        tags = tags + ["mac"],
        target_compatible_with = ["@platforms//os:linux"],
        exec_group_compatible_with = _ON_A_MAC,
        **kwargs
    )
