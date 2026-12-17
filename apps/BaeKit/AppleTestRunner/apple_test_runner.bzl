"""Report the result of the Apple runner, including failures before its post_action."""

load("@rules_apple//apple:providers.bzl", "AppleDeviceTestRunnerInfo", "AppleTestRunnerInfo", "apple_provider")

def _apple_test_runner_impl(ctx):
    runner = ctx.attr.runner[AppleTestRunnerInfo]
    template = ctx.actions.declare_file(ctx.label.name + ".template.sh")
    # Both hosted runners prepare the app and test bundle before calling
    # Xcode. Wrap that command at template creation, so a change to the
    # upstream entry point fails the build instead of losing foreground turns.
    ctx.actions.run_shell(
        inputs = [ctx.file._template, runner.test_runner_template],
        outputs = [template],
        arguments = [
            ctx.file._template.path,
            runner.test_runner_template.path,
            template.path,
            ctx.attr.hosted_app,
            ctx.file._focus.short_path,
        ],
        command = """awk -v runner="$2" -v app="$4" -v focus="$5" '
            /^# APPLE_RUNNER$/ {
                while ((read_line = (getline line < runner)) > 0) {
                    if (app != "" && line ~ /^[[:space:]]*xcodebuild test-without-building /) {
                        launches++
                        sub(/xcodebuild /, "python3 " focus " " app " xcodebuild ", line)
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
                if (app != "" && launches != 1) {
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
    if ctx.attr.hosted_app:
        runfiles = runfiles.merge(ctx.runfiles(files = [ctx.file._focus]))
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
    attrs = {
        "host_environment": attr.string_dict(),
        "hosted_app": attr.string(values = ["", "mac", "iphone"]),
        "_focus": attr.label(default = Label("//apps/BaeKit/AppleTestRunner:apple_test_focus.py"), allow_single_file = True),
        "runner": attr.label(mandatory = True, providers = [AppleTestRunnerInfo]),
        "_report": attr.label(default = Label("//apps/BaeKit/AppleTestRunner:apple_test_results.py"), allow_single_file = True),
        "_template": attr.label(default = Label("//apps/BaeKit/AppleTestRunner:apple_test_runner.template.sh"), allow_single_file = True),
    },
)
