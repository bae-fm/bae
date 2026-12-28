"""The test bundles of the Mac app, as `bazel test` runs them."""

load("@bazel_skylib//rules:write_file.bzl", "write_file")
load("@rules_apple//apple:macos.bzl", "macos_ui_test", "macos_unit_test")
load("@rules_apple//apple/testing/default_runner:macos_test_runner.bzl", "macos_test_runner")
load("@rules_cc//cc:objc_library.bzl", "objc_library")
load("@shots//shots:shots_test.bzl", "shots_test")
load("//apps/BaeKit/AppleTestRunner:apple_test_runner.bzl", "FOREGROUND_TEST_TIMEOUT", "apple_test_runner", "foreground_limit")
load("//bazel:shots.bzl", "compared_shots_tags", "shots_env_inherit", "shots_properties", "shots_room", "shots_tags")
load("//bazel:test_kind.bzl", "kind_tag")
load("//bazel:view_comparisons.bzl", "EXACT_VIEW_COMPARISONS")
load("//bazel/test_cases:test_cases.bzl", "swift_test_case_lists", "test_case_limit")
load(":ui_test_runner.bzl", "macos_ui_test_runner")

# The name rules_apple's macOS test run gives the bundle it runs
# (macos_test_runner.template.xctestrun), whatever the target is called.
_XCTESTRUN_TARGET = "BazelMacOSTests"

def _tags(opens_windows, by_name = False, ci = False, launch_per_run = False):
    """A test's tags.

    The macOS sandbox refuses the tests what they need: Swift Testing's exit
    tests refuse a sandboxed host, and Now Playing's info center never answers
    one. A test that opens windows is tagged `display`, and a whole suite that
    only CI runs `ci`, so that a run can select or filter them. A test that
    runs only when a run names it, a `ci` suite among them, is `manual`, which
    leaves it out of `//...` and `--affected`. A test that changes its library
    for good is tagged `launch-per-run`, so that builds repeats it in a new
    launch for each run.
    """
    return (["no-sandbox"] +
            (["launch-per-run"] if launch_per_run else []) +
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
        most_cases = None,
        ci = False,
        by_name = False,
        launch_per_run = False,
        shots = None,
        shots_parts = 1):
    """A Mac test bundle hosted in `test_host`, and its `bazel test` target.

    `bazel test` runs the bundle's tests in the host through xcodebuild, with
    the scheme's environment and the host's command line arguments.
    `--test_filter=[<Module>.]<Type>[/<test>()]` runs one type or test, and a
    comma list of them runs each. A name with no module runs the type of that
    name in each of the bundle's modules.

    With `most_cases`, the build of the target's case list fails when the
    list holds more cases than that, so that a target whose cases no longer
    fit its time limit fails before CI runs it.

    Args:
        name: the bundle's name.
        test_host: the app the bundle runs in.
        deps: the Swift modules of its tests, which the bundle links, each
            label named for its module (bae_swift_test_library).
        timeout: Bazel's limit of a whole run. A run of window tests, whose
            cases take the Mac's foreground turns, spends it on its own work
            alone (apple_test_runner.bzl, `foreground_limit`), except in a
            shots bundle, whose runs `timeout` alone limits.
        kind: what kind of test the bundle's tests are (bazel/test_kind.bzl).
        data: what the bundle carries in its resources.
        principal_class: the class XCTest makes before the first test.
        env: the environment of the host app.
        command_line_args: the host app's arguments.
        pre_action: a step to run before xcodebuild, such as one that writes
            the library the host opens.
        opens_windows: whether the tests open windows. Their runs take the
            Mac's foreground in turns, so the bundle's principal class
            registers with the runner (HostForeground).
        most_cases: the most cases the target may run, if it has a most.
        ci: whether a whole run of the bundle is for CI alone.
        by_name: whether the bundle runs only when a run names it, as a bundle
            of one module does that a whole bundle also runs.
        launch_per_run: whether the bundle's cases change their library for
            good, so that each repeat of a run needs a new launch and library
            (builds repeats other hosted targets in one launch).
        shots: the Swift Testing type, as <Module>.<Type>, whose test takes the
            bundle's Mac shots (bazel/shots.bzl), if it has one. The target `name` then runs that
            type alone, which Bazel's `timeout` alone limits, the target
            `compared_shots` runs it for selected scenes and compares each with
            its board, and the target `name`Tests runs the bundle's other tests.
        shots_parts: the parts a whole capture of the shots runs in, each a
            shard of the target `name` that launches the host on a display of
            its own and takes its part of the scenes (ShotPart in the shots
            harness). `builds shots take` runs a take of fewer scenes in fewer
            parts.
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
    # A bundle that opens windows takes the Mac's foreground in turns, which
    # the runner hands out: each case and each shot, from the step that needs
    # the Mac's key focus. Its host's launch takes none
    # (apple_test_focus.py).
    hosted = opens_windows
    host_environment = dict(env)
    if hosted:
        host_environment.update(EXACT_VIEW_COMPARISONS)
    apple_test_runner(
        name = name + "_runner",
        host_environment = host_environment,
        foreground = "mac" if hosted else "",
        place_test_host = True,
        runner = name + "_xcode_runner",
    )

    # A hosted run's limit leaves out its waits for other runs' foreground
    # turns, under Bazel's ceiling. A shots bundle's limit is the long size,
    # which leaves no room for a ceiling above it, so its runs keep it.
    own_limit = hosted and not shots
    run_env = foreground_limit(timeout) if own_limit else {}
    run_timeout = FOREGROUND_TEST_TIMEOUT if own_limit else timeout

    # AutoFill opens a window of its own beside a focused text field, which
    # takes the Mac's key focus from whichever run holds the foreground, so a
    # hosted test's app starts with AutoFill's field heuristics off, through
    # `NSAutoFillHeuristicsEnabled`, a user default of AppKit that Apple does
    # not document. AppKit documents no setting of an app that turns AutoFill
    # off, and a field's `contentType` would change the fields of the product.
    # A key focus check's error names the default (KeyFocusCheck.swift). A
    # shots run launches without it, since the boards draw AutoFill's button
    # under an empty focused secure field.
    test_line = command_line_args
    if hosted:
        test_line = test_line + ["-NSAutoFillHeuristicsEnabled", "NO"]
    test_host_args = ["--command_line_args=" + ",".join(test_line)] if test_line else []
    shots_host_args = ["--command_line_args=" + ",".join(command_line_args)] if command_line_args else []

    # The cases each target runs, which CI's test report counts
    # (bazel/test_cases/test_cases.bzl): the target `name` runs the shots type
    # alone when there is one.
    lists = {name + "Tests": ["-" + shots], name: [shots]} if shots else {name: []}
    test_cases = swift_test_case_lists(
        name = name + "_test_cases",
        bundle = ":%s.__internal__.__test_bundle" % name,
        lists = lists,
        platform = "macOS",
    )
    tested = name + "Tests" if shots else name
    if most_cases != None:
        test_case_limit(
            name = tested + "_most_cases",
            cases = test_cases[tested],
            most = most_cases,
        )

    # Swift Testing starts every suite at once unless xcodebuild turns
    # parallel testing off. The window tests share one screen and main actor.
    args = [
        "--xcodebuild_args=-parallel-testing-enabled",
        "--xcodebuild_args=NO",
    ] + test_host_args

    # XCTest stops a test that runs past a minute, the least it allows,
    # reports it failed and goes on with the rest. A hosted case's minute
    # would count its waits for other runs' foreground turns, so a hosted
    # run's own-time limit and its hold limit on each turn stop it instead
    # (apple_test_focus.py).
    if not hosted:
        args += [
            "--xcodebuild_args=-test-timeouts-enabled",
            "--xcodebuild_args=YES",
            "--xcodebuild_args=-default-test-execution-time-allowance",
            "--xcodebuild_args=60",
        ]

    if shots:
        args.append("--xcodebuild_args=-skip-testing:%s/%s" % (_XCTESTRUN_TARGET, shots))
        # The capture takes every scene in one test, and the renderer's own
        # tests open windows on the same display, so each runs in a run of
        # its own.
        shots_args = shots_host_args + ["--xcodebuild_args=-only-testing:%s/%s" % (_XCTESTRUN_TARGET, shots)]
        macos_unit_test(
            name = name,
            args = shots_args,
            env_inherit = shots_env_inherit("mac"),
            exec_properties = shots_properties("mac", _display(opens_windows)),
            infoplists = infoplists,
            minimum_os_version = "15.0",
            runner = name + "_runner",
            shard_count = shots_parts,
            tags = _tags(opens_windows) + shots_tags("mac"),
            test_cases = [test_cases[name]],
            test_host = test_host,
            timeout = timeout,
            deps = deps + [name + "_resources"],
        )
        shots_test(
            name = "compared_shots",
            args = shots_args,
            capture = ":" + name,
            exec_properties = shots_room("mac", _display(opens_windows)),
            platform = "mac",
            shard_count = shots_parts,
            tags = _tags(opens_windows) + compared_shots_tags("mac"),
            timeout = timeout,
        )

    macos_unit_test(
        name = tested,
        args = args,
        env = run_env,
        exec_properties = _display(opens_windows),
        infoplists = infoplists,
        minimum_os_version = "15.0",
        runner = name + "_runner",
        tags = _tags(opens_windows, by_name = by_name, ci = ci, launch_per_run = launch_per_run) + [kind_tag(kind)],
        test_cases = [test_cases[tested]],
        test_host = test_host,
        timeout = run_timeout,
        deps = deps + [name + "_resources"],
    )

def bae_mac_ui_test(name, test_host, deps, timeout, kind, ci = False):
    """A Mac UI test bundle, which drives `test_host` as a person would.

    `bazel test` runs it in a copy of Xcode's XCTRunner app
    (ui_test_runner.template.sh), on a Mac whose screen is free. XCUIApplication
    takes the Mac's own focus, mouse and keyboard, which the window tests of
    the display worker take in turns, so the run holds one foreground turn
    from Xcode's start to its end (apple_test_focus.py).

    Args:
        name: the bundle's name.
        test_host: the app the tests launch.
        deps: the Swift modules of its tests, which the bundle links.
        timeout: the run's own-time limit, which leaves out its wait for
            other runs' foreground turns (apple_test_runner.bzl,
            `foreground_limit`). The run holds its one turn for its whole
            run, so the limit also bounds how long the run keeps other
            runs out of the foreground.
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
        foreground = "ui",
        runner = name + "_xcode_runner",
    )
    macos_ui_test(
        name = name,
        env = foreground_limit(timeout),
        exec_properties = _display(True),
        minimum_os_version = "15.0",
        runner = name + "_runner",
        tags = _tags(True, ci = ci) + [kind_tag(kind)],
        test_cases = [test_cases[name]],
        test_host = test_host,
        timeout = FOREGROUND_TEST_TIMEOUT,
        deps = deps,
    )
