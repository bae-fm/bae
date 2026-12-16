"""The runner of a macOS UI test bundle (macos_ui_test) under `bazel test`."""

load("@rules_apple//apple:providers.bzl", "apple_provider")

def _macos_ui_test_runner_impl(ctx):
    return [
        apple_provider.make_apple_test_runner_info(
            test_runner_template = ctx.file._template,
            execution_requirements = {"requires-darwin": ""},
        ),
    ]

macos_ui_test_runner = rule(
    doc = "Run a macOS UI test bundle in a copy of Xcode's XCTRunner app.",
    implementation = _macos_ui_test_runner_impl,
    attrs = {
        "_template": attr.label(
            default = Label("//bazel/macos:ui_test_runner.template.sh"),
            allow_single_file = True,
        ),
    },
)
