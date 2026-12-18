"""The test bundles of the Mac app, as `bazel test` runs them."""

load("@bazel_skylib//rules:write_file.bzl", "write_file")
load("@rules_apple//apple:macos.bzl", "macos_ui_test", "macos_unit_test")
load("@rules_apple//apple/internal/testing:macos_rules.bzl", macos_unit_test_rule = "macos_unit_test")
load("@rules_apple//apple/testing/default_runner:macos_test_runner.bzl", "macos_test_runner")
load("@rules_cc//cc:objc_library.bzl", "objc_library")
load("//apps/BaeKit/AppleTestRunner:apple_test_runner.bzl", "FOREGROUND_TEST_TIMEOUT", "apple_test_runner", "foreground_limit")
load("//bazel:shots.bzl", "shots_env_inherit", "shots_properties", "shots_tags")
load("//bazel:test_kind.bzl", "kind_tag")
load("//bazel/test_cases:test_cases.bzl", "swift_test_case_lists")
load(":ui_test_runner.bzl", "macos_ui_test_runner")

# The name rules_apple's macOS test run gives the bundle it runs
# (macos_test_runner.template.xctestrun), whatever the target is called.
_XCTESTRUN_TARGET = "BazelMacOSTests"

def _tags(opens_windows, by_name = False, ci = False):
    """A test's tags.

    The macOS sandbox refuses the tests what they need: Swift Testing's exit
    tests refuse a sandboxed host, and Now Playing's info center never answers
    one. A test that opens windows is tagged `display`, and a whole suite that
    only CI runs `ci`, so that a run can select or filter them. A test that
    runs only when a run names it, a `ci` suite among them, is `manual`, which
    leaves it out of `//...` and `--affected`.
    """
    return (["no-sandbox"] +
            (["display"] if opens_windows else []) +
            (["ci"] if ci else []) +
            (["manual"] if by_name or ci else []))

def _display(opens_windows):
    """The tests open windows, so they run only on a Mac whose screen is free."""
    return {"display": "1", "pool": "display"} if opens_windows else {}

def bae_mac_test(
        name,
        test_host,
        deps,
        timeout,
        kind,
        data = [],
        principal_class = None,
        env = {},
        command_line_args = [],
        pre_action = None,
        opens_windows = False,
        groups = [],
        ci = False,
        by_name = False,
        shots = None):
    """A Mac test bundle hosted in `test_host`, and its `bazel test` target.

    `bazel test` runs the bundle's tests in the host through xcodebuild, with
    the scheme's environment and the host's command line arguments.
    `--test_filter=[<Module>.]<Type>[/<test>()]` runs one type or test, and a
    comma list of them runs each. A name with no module runs the type of that
    name in each of the bundle's modules.

    With `groups`, the bundle's tests run in several targets, each with one
    launch of the host: `name`_1, `name`_2 and so on run the classes of each
    group, and the last runs every class that no group lists. `name` still
    runs the whole bundle, and only when a run names it, such as with
    `--test_filter`.

    Args:
        name: the bundle's name.
        test_host: the app the bundle runs in.
        deps: the Swift modules of its tests, which the bundle links, each
            label named for its module (bae_swift_test_library).
        timeout: Bazel's limit of a whole run. A run of window tests, whose
            cases take the Mac's foreground turns, spends it on its own work
            alone (apple_test_runner.bzl, `foreground_limit`).
        kind: what kind of test the bundle's tests are (bazel/test_kind.bzl).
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
        by_name: whether the bundle runs only when a run names it, as a bundle
            of one module does that a whole bundle also runs.
        shots: the Swift Testing type, as <Module>.<Type>, whose test takes the
            bundle's Mac shots (bazel/shots.bzl), if it has one. The target `name` then runs that
            type alone, which Bazel's `timeout` alone limits, and the target
            `name`Tests runs the bundle's other tests.
    """
    # The bundle's resources, which rules_apple takes from its libraries'
    # data.
    objc_library(
        name = name + "_resources",
        testonly = True,
        data = data,
        # A Linux build analyzes it otherwise, and fails with no Apple C
        # toolchain (.bazelrc, `box`).
        target_compatible_with = ["@platforms//os:macos"],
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

    macos_test_runner(
        name = name + "_xcode_runner",
        pre_action = pre_action,
        swift_test_modules = [Label(dep).name for dep in deps],
    )
    hosted = opens_windows and not shots
    apple_test_runner(
        name = name + "_runner",
        host_environment = env,
        hosted_app = "mac" if hosted else "",
        runner = name + "_xcode_runner",
    )

    # A hosted run's limit leaves out its waits for other runs' foreground
    # turns, under Bazel's ceiling.
    run_env = foreground_limit(timeout) if hosted else {}
    run_timeout = FOREGROUND_TEST_TIMEOUT if hosted else timeout

    host_args = ["--command_line_args=" + ",".join(command_line_args)] if command_line_args else []

    # The cases each target runs, which CI's test report counts
    # (bazel/test_cases/test_cases.bzl): the target `name` runs the shots type
    # alone when there is one, and each group's target its group's classes.
    rest = ["-" + test_class for group in groups for test_class in group]
    lists = {name + "Tests": ["-" + shots], name: [shots]} if shots else {name: []}
    if groups:
        for number, classes in enumerate(groups + [rest], 1):
            lists["%s_%d" % (name, number)] = classes + (["-" + shots] if shots else [])
    test_cases = swift_test_case_lists(
        name = name + "_test_cases",
        bundle = ":%s.__internal__.__test_bundle" % name,
        lists = lists,
        platform = "macOS",
    )

    # XCTest stops a test that runs past a minute, the least it allows,
    # reports it failed and goes on with the rest. Swift Testing starts every
    # suite at once unless xcodebuild turns parallel testing off. The window
    # tests share one screen and main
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
            env_inherit = shots_env_inherit("mac"),
            exec_properties = shots_properties("mac", _display(opens_windows)),
            infoplists = infoplists,
            minimum_os_version = "15.0",
            runner = name + "_runner",
            tags = _tags(opens_windows) + shots_tags("mac"),
            test_cases = [test_cases[name]],
            test_host = test_host,
            timeout = timeout,
            deps = deps + [name + "_resources"],
        )

    macos_unit_test(
        name = name + "Tests" if shots else name,
        args = args,
        env = run_env,
        exec_properties = _display(opens_windows),
        infoplists = infoplists,
        minimum_os_version = "15.0",
        runner = name + "_runner",
        tags = _tags(opens_windows, by_name = by_name or bool(groups), ci = ci) + [kind_tag(kind)],
        test_cases = [test_cases[name + "Tests" if shots else name]],
        test_host = test_host,
        timeout = run_timeout,
        deps = deps + [name + "_resources"],
    )

    if not groups:
        return

    # Skips what the groups list, so a class no group lists runs here.
    for number, classes in enumerate(groups + [rest], 1):
        # The test rule alone, over the bundle that macos_unit_test made.
        macos_unit_test_rule(
            name = "%s_%d" % (name, number),
            args = args,
            env = run_env,
            exec_properties = _display(opens_windows),
            minimum_os_version = "15.0",
            runner = name + "_runner",
            tags = _tags(opens_windows, by_name = ci) + [kind_tag(kind)],
            test_cases = [test_cases["%s_%d" % (name, number)]],
            test_filter = ",".join(classes),
            test_host = test_host,
            timeout = run_timeout,
            deps = [":%s.__internal__.__test_bundle" % name],
        )

def bae_mac_ui_test(name, test_host, deps, timeout, kind, ci = False):
    """A Mac UI test bundle, which drives `test_host` as a person would.

    `bazel test` runs it in a copy of Xcode's XCTRunner app
    (ui_test_runner.template.sh), on a Mac whose screen is free.

    Args:
        name: the bundle's name.
        test_host: the app the tests launch.
        deps: the Swift modules of its tests, which the bundle links.
        timeout: Bazel's limit of a whole run.
        kind: what kind of test the bundle's tests are (bazel/test_kind.bzl).
        ci: whether a whole run of the bundle is for CI alone.
    """
    test_cases = swift_test_case_lists(
        name = name + "_test_cases",
        bundle = ":%s.__internal__.__test_bundle" % name,
        lists = {name: []},
        platform = "macOS",
    )
    macos_ui_test_runner(name = name + "_xcode_runner")
    apple_test_runner(
        name = name + "_runner",
        runner = name + "_xcode_runner",
    )
    macos_ui_test(
        name = name,
        # XCUIApplication takes the Mac's own focus, mouse and keyboard, which
        # the other window tests of the display worker share, so the worker
        # runs this test alone (builds' worker-action).
        env = {"BUILDS_DRIVES_INPUT": "1"},
        exec_properties = _display(True),
        minimum_os_version = "15.0",
        runner = name + "_runner",
        tags = _tags(True, ci = ci) + [kind_tag(kind)],
        test_cases = [test_cases[name]],
        test_host = test_host,
        timeout = timeout,
        deps = deps,
    )
