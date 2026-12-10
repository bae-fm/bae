"""The runner of a macOS UI test bundle (macos_ui_test) under `bazel test`."""

load("@rules_apple//apple:providers.bzl", "apple_provider")

def _macos_ui_test_runner_impl(ctx):
    template = ctx.actions.declare_file(ctx.label.name + ".template.sh")
    ctx.actions.expand_template(
        template = ctx.file._template,
        output = template,
        # The %(...)s values that rules_apple's test rule fills in stay.
        substitutions = {"%(post_action)s": ctx.executable.post_action.short_path},
    )
    return [
        apple_provider.make_apple_test_runner_info(
            test_runner_template = template,
            execution_requirements = {"requires-darwin": ""},
        ),
        DefaultInfo(runfiles = ctx.attr.post_action[DefaultInfo].default_runfiles),
    ]

macos_ui_test_runner = rule(
    doc = """Runs a macOS UI test bundle in a copy of Xcode's XCTRunner app,
which drives its test host (bazel/macos/ui_test_runner.template.sh), and then
`post_action`, which decides whether the run passed, with the run's
TEST_EXIT_CODE, TEST_LOG_FILE and TEST_XCRESULT_BUNDLE_PATH.""",
    implementation = _macos_ui_test_runner_impl,
    attrs = {
        "post_action": attr.label(executable = True, cfg = "exec", mandatory = True),
        "_template": attr.label(
            default = ":ui_test_runner.template.sh",
            allow_single_file = True,
        ),
    },
)
