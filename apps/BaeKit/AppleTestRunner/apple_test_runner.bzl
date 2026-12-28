"""Report the result of the Apple runner, including failures before its post_action."""

load("@rules_apple//apple:providers.bzl", "AppleDeviceTestRunnerInfo", "AppleTestRunnerInfo", "apple_provider")
load("//bazel:platform_independent.bzl", "platform_independent")

# Bazel's seconds for each test size.
_SIZE_SECONDS = {"short": 60, "moderate": 300}

# Bazel's timeout of a test that takes the Mac's foreground turns: a hosted
# test, whose cases take turns, and whose launch takes one on an iPhone, or a UI
# test, whose run holds one.
# The runner holds the run to its own-time limit (`foreground_limit`), which
# leaves out the time the run waits for other runs' turns, so Bazel's timeout
# is only a ceiling over that wait. NativeLink's workers end an
# action after 30 minutes, so the ceiling stays below Bazel's "eternal".
FOREGROUND_TEST_TIMEOUT = "long"

def foreground_limit(timeout):
    """The environment that gives a test that takes foreground turns the
    own-time limit `timeout`.

    Args:
        timeout: the size whose seconds the run may spend on its own work,
            below `FOREGROUND_TEST_TIMEOUT`.

    Returns:
        The variable that apple_test_focus.py reads.
    """
    if timeout not in _SIZE_SECONDS:
        fail("A foreground test's own-time limit stays below its ceiling, %s: %s" % (FOREGROUND_TEST_TIMEOUT, timeout))
    return {"BAE_OWN_TIME_LIMIT_SECONDS": str(_SIZE_SECONDS[timeout])}

def _apple_test_runner_impl(ctx):
    runner = ctx.attr.runner[AppleTestRunnerInfo]
    template = ctx.actions.declare_file(ctx.label.name + ".template.sh")
    # The hosted runners and the Mac UI test runner prepare the app and test
    # bundle before calling Xcode. Wrap that command at template creation, so
    # a change to the upstream entry point fails the build instead of losing
    # foreground turns.
    # The hosted runs skip Xcode's system log archive on a failure. Collecting
    # the archive delays the verdict after the test has already reported its
    # assertion. Xcode still writes the test results and the runner sends the
    # case timings, assertions and output to Bazel.
    ctx.actions.run_shell(
        inputs = [ctx.file._template, runner.test_runner_template],
        outputs = [template],
        arguments = [
            ctx.file._template.path,
            runner.test_runner_template.path,
            template.path,
            ctx.attr.foreground,
            ctx.file._focus.short_path,
            ctx.file._host.short_path if ctx.attr.place_test_host else "",
        ],
        command = """awk -v runner="$2" -v foreground="$4" -v focus="$5" -v host="$6" '
            /^# PLACE_TEST_HOST$/ {
                if (host != "") {
                    print "    python3 " host " \\"%(test_host_path)s\\" --"
                }
                next
            }
            /^# APPLE_RUNNER$/ {
                while ((read_line = (getline line < runner)) > 0) {
                    if (foreground != "" && line ~ /^[[:space:]]*xcodebuild test-without-building /) {
                        launches++
                        sub(/xcodebuild /, "python3 " focus " " foreground " xcodebuild ", line)
                        if (foreground != "ui") {
                            sub(/ test-without-building /, " test-without-building -collect-test-diagnostics never ", line)
                        }
                    }
                    print line
                }
                if (read_line < 0) {
                    print "Cannot read " runner > "/dev/stderr"
                    exit 1
                }
                next
            }
            { print }
            END {
                if (foreground != "" && launches != 1) {
                    print runner " must call xcodebuild test-without-building once" > "/dev/stderr"
                    exit 1
                }
            }
        ' "$1" > "$3" """,
        mnemonic = "AppleTestRunnerTemplate",
    )
    runfiles = ctx.attr.runner[DefaultInfo].default_runfiles.merge(
        ctx.runfiles(files = [ctx.file._report]),
    )
    if ctx.attr.foreground:
        runfiles = runfiles.merge(ctx.runfiles(files = [ctx.file._focus]))
    if ctx.attr.place_test_host:
        runfiles = runfiles.merge(ctx.runfiles(files = [ctx.file._host]))
    # The Mac runner expands TEST_TMPDIR when it writes the host environment
    # in the xctestrun file. Leave the home of Bazel's tools and Xcode alone.
    host_environment = dict(getattr(runner, "test_environment", {}))
    host_environment.update(ctx.attr.host_environment)
    providers = [
        apple_provider.make_apple_test_runner_info(
            execution_environment = getattr(runner, "execution_environment", {}),
            execution_requirements = runner.execution_requirements,
            test_environment = host_environment,
            test_runner_template = template,
        ),
        DefaultInfo(runfiles = runfiles),
    ]
    if AppleDeviceTestRunnerInfo in ctx.attr.runner:
        providers.append(ctx.attr.runner[AppleDeviceTestRunnerInfo])
    return providers

apple_test_runner = rule(
    implementation = _apple_test_runner_impl,
    cfg = platform_independent,
    attrs = {
        "host_environment": attr.string_dict(),
        # How the run takes the Mac's foreground (apple_test_focus.py): as
        # the hosted "mac" app, whose cases take turns, the hosted "iphone"
        # app, whose launch and cases take turns,
        # as a "ui" test run, which holds one turn throughout, or not at all.
        "foreground": attr.string(values = ["", "mac", "iphone", "ui"]),
        # Whether the run launches its test host from the Mac's test-host
        # folder, which apple_test_host.py places it in, as a Mac test does:
        # macOS scans an app the first time it starts it from a file, with a
        # window that takes the Mac's key focus, so the step scans each build's
        # copy once, with no window.
        "place_test_host": attr.bool(),
        "_focus": attr.label(default = Label("//apps/BaeKit/AppleTestRunner:apple_test_focus.py"), allow_single_file = True),
        "_host": attr.label(default = Label("//apps/BaeKit/AppleTestRunner:apple_test_host.py"), allow_single_file = True),
        "runner": attr.label(mandatory = True, providers = [AppleTestRunnerInfo]),
        "_report": attr.label(default = Label("//apps/BaeKit/AppleTestRunner:apple_test_results.py"), allow_single_file = True),
        "_template": attr.label(default = Label("//apps/BaeKit/AppleTestRunner:apple_test_runner.template.sh"), allow_single_file = True),
    },
)
