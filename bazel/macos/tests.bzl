"""The test bundles of the Mac app, as `bazel test` runs them."""

load("@bazel_skylib//rules:write_file.bzl", "write_file")
load("@rules_apple//apple:macos.bzl", "macos_ui_test", "macos_unit_test")
load("@rules_apple//apple/testing/default_runner:macos_test_runner.bzl", "macos_test_runner")
load("@rules_swift//swift:swift.bzl", "swift_library")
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

def _tags(ci):
    """A bundle's tags.

    The macOS sandbox refuses the tests what they need: Swift Testing's exit
    tests refuse a sandboxed host, and Now Playing's info center never answers
    one. A whole run of a bundle tagged `ci-only` is for CI alone
    (`--test_tag_filters=-ci-only` leaves it out), and a change's check runs
    the tests it touches by name.
    """
    return ["no-sandbox"] + (["ci-only"] if ci else [])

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
        ci = False):
    """A Mac test bundle hosted in `test_host`, and its `bazel test` target.

    `bazel test` runs the bundle's tests in the host through xcodebuild, with
    the scheme's environment and the host's command line arguments.
    `--test_filter=<Type>[/<test>()]` runs one type or test.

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
        ci: whether a whole run of the bundle is for CI alone.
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
    ]
    if command_line_args:
        args.append("--command_line_args=" + ",".join(command_line_args))

    macos_unit_test(
        name = name,
        args = args,
        env = env,
        exec_properties = _display(opens_windows),
        infoplists = infoplists,
        minimum_os_version = "15.0",
        runner = name + "_runner",
        tags = _tags(ci),
        test_host = test_host,
        timeout = timeout,
        deps = [name + "_lib"],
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
