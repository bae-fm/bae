"""The test bundles of the Mac app, as `bazel test` runs them."""

load("@bazel_skylib//rules:write_file.bzl", "write_file")
load("@rules_apple//apple:macos.bzl", "macos_ui_test", "macos_unit_test")
load("@rules_apple//apple/internal/testing:macos_rules.bzl", macos_unit_test_rule = "macos_unit_test")
load("@rules_apple//apple/testing/default_runner:macos_test_runner.bzl", "macos_test_runner")
load("@rules_swift//swift:swift.bzl", "swift_library")
load("//bazel:shots.bzl", "shots_properties", "shots_tags")
load(":python_step.bzl", "python_step")
load(":ui_test_runner.bzl", "macos_ui_test_runner")

def harness(names):
    """The files of the Mac shots harness that a bundle compiles.

    Args:
        names: the files' names, without their extension.

    Returns:
        The files' labels in the shots harness's repository.
    """
    return ["@shots_harness//:mac/" + name + ".swift" for name in names]

# The name rules_apple's macOS test run gives the bundle it runs
# (macos_test_runner.template.xctestrun), whatever the target is called.
_XCTESTRUN_TARGET = "BazelMacOSTests"

def _tags(by_name):
    """A test's tags.

    The macOS sandbox refuses the tests what they need: Swift Testing's exit
    tests refuse a sandboxed host, and Now Playing's info center never answers
    one. A test that runs only when a run names it is `manual`, which leaves it
    out of `//...` and `--affected`.
    """
    return ["no-sandbox"] + (["manual"] if by_name else [])

def _display(opens_windows):
    """The tests open windows, so they run only on a Mac whose screen is free."""
    return {"display": "1", "pool": "display"} if opens_windows else {}

def _results_step(name):
    """The step after a bundle's run that decides whether it passed."""
    python_step(
        name = name + "_results",
        script = "//bazel/macos:test_results.py",
    )

def bae_mac_test(
        name,
        srcs,
        test_host,
        copts,
        deps,
        timeout,
        data = [],
        principal_class = None,
        env = {},
        command_line_args = [],
        pre_action = None,
        opens_windows = False,
        groups = [],
        ci = False,
        shots = None):
    """A Mac test bundle hosted in `test_host`, and its `bazel test` target.

    `bazel test` runs the bundle's tests in the host through xcodebuild, with
    the scheme's environment and the host's command line arguments.
    `--test_filter=<Type>[/<test>()]` runs one type or test.

    With `groups`, the bundle's tests run in several targets, each with one
    launch of the host: `name`_1, `name`_2 and so on run the classes of each
    group, and the last runs every class that no group lists. `name` still
    runs the whole bundle, and only when a run names it, such as with
    `--test_filter`.

    Args:
        name: the bundle's name, and its module's.
        srcs: its Swift files.
        test_host: the app the bundle runs in.
        copts: the Swift compiler's flags.
        deps: the libraries the tests use.
        timeout: Bazel's limit of a whole run.
        data: what the bundle carries in its resources.
        principal_class: the class XCTest makes before the first test.
        env: the environment of the host app.
        command_line_args: the host app's arguments.
        pre_action: a step to run before xcodebuild, such as one that writes
            the library the host opens.
        opens_windows: whether the tests open windows.
        groups: lists of the bundle's test classes, one list for each target
            but the last.
        ci: whether a whole run of the bundle is for CI alone.
        shots: the type of the bundle whose test takes the Mac shots
            (bazel/shots.bzl), if it has one. The target `name` then runs that
            type alone, which Bazel's `timeout` alone limits, and the target
            `name`Tests runs the bundle's other tests.
    """
    swift_library(
        name = name + "_lib",
        testonly = True,
        srcs = srcs,
        copts = copts,
        data = data,
        module_name = name,
        deps = deps,
    )

    infoplists = None
    if principal_class:
        write_file(
            name = name + "_infoplist",
            out = name + "-Info.plist",
            content = [
                '<?xml version="1.0" encoding="UTF-8"?>',
                '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">',
                '<plist version="1.0">',
                "<dict>",
                "\t<key>NSPrincipalClass</key>",
                "\t<string>" + principal_class + "</string>",
                "</dict>",
                "</plist>",
            ],
        )
        infoplists = [name + "_infoplist"]

    _results_step(name)
    macos_test_runner(
        name = name + "_runner",
        pre_action = pre_action,
        post_action = name + "_results",
        post_action_determines_exit_code = True,
    )

    host_args = ["--command_line_args=" + ",".join(command_line_args)] if command_line_args else []

    # XCTest stops a test that runs past a minute, the least it allows,
    # reports it failed and goes on with the rest. Swift Testing starts every
    # suite at once unless xcodebuild turns parallel testing off, as the
    # app's Xcode schemes do: the window tests share one screen and main
    # actor, and run together they pass their minute.
    args = [
        "--xcodebuild_args=-parallel-testing-enabled",
        "--xcodebuild_args=NO",
        "--xcodebuild_args=-test-timeouts-enabled",
        "--xcodebuild_args=YES",
        "--xcodebuild_args=-default-test-execution-time-allowance",
        "--xcodebuild_args=60",
    ] + host_args

    if shots:
        args.append("--xcodebuild_args=-skip-testing:%s/%s" % (_XCTESTRUN_TARGET, shots))
        # The capture takes every scene in one test, and the renderer's own
        # tests open windows on the same display, so each runs in a run of
        # its own.
        macos_unit_test(
            name = name,
            args = host_args + ["--xcodebuild_args=-only-testing:%s/%s" % (_XCTESTRUN_TARGET, shots)],
            env = env,
            exec_properties = shots_properties(_display(opens_windows)),
            infoplists = infoplists,
            minimum_os_version = "15.0",
            runner = name + "_runner",
            tags = _tags(ci) + shots_tags("mac"),
            test_host = test_host,
            timeout = timeout,
            deps = [name + "_lib"],
        )

    macos_unit_test(
        name = name + "Tests" if shots else name,
        args = args,
        env = env,
        exec_properties = _display(opens_windows),
        infoplists = infoplists,
        minimum_os_version = "15.0",
        runner = name + "_runner",
        tags = _tags(ci or bool(groups)),
        test_host = test_host,
        timeout = timeout,
        deps = [name + "_lib"],
    )

    if not groups:
        return

    # Skips what the groups list, so a class no group lists runs here.
    rest = ["-" + test_class for group in groups for test_class in group]
    for number, classes in enumerate(groups + [rest], 1):
        # The test rule alone, over the bundle that macos_unit_test made.
        macos_unit_test_rule(
            name = "%s_%d" % (name, number),
            args = args,
            env = env,
            exec_properties = _display(opens_windows),
            minimum_os_version = "15.0",
            runner = name + "_runner",
            tags = _tags(ci),
            test_filter = ",".join(classes),
            test_host = test_host,
            timeout = timeout,
            deps = [":%s.__internal__.__test_bundle" % name],
        )

def bae_mac_ui_test(name, srcs, test_host, deps, timeout, ci = False):
    """A Mac UI test bundle, which drives `test_host` as a person would.

    `bazel test` runs it in a copy of Xcode's XCTRunner app
    (ui_test_runner.template.sh), on a Mac whose screen is free.

    Args:
        name: the bundle's name, and its module's.
        srcs: its Swift files.
        test_host: the app the tests launch.
        deps: the libraries the tests use.
        timeout: Bazel's limit of a whole run.
        ci: whether a whole run of the bundle is for CI alone.
    """
    swift_library(
        name = name + "_lib",
        testonly = True,
        srcs = srcs,
        copts = ["-swift-version", "6"],
        module_name = name,
        deps = deps,
    )
    _results_step(name)
    macos_ui_test_runner(
        name = name + "_runner",
        post_action = name + "_results",
    )
    macos_ui_test(
        name = name,
        exec_properties = _display(True),
        minimum_os_version = "15.0",
        runner = name + "_runner",
        tags = _tags(ci),
        test_host = test_host,
        timeout = timeout,
        deps = [name + "_lib"],
    )
