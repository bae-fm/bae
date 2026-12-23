"""The runner of the hosted tests, which run the iPhone app on this Mac.

It is rules_apple's iOS runner (`runner`) with a start of its own
(mac-runner-header.sh), which names this Mac as the destination.
"""

load("@rules_apple//apple:providers.bzl", "AppleTestRunnerInfo", "apple_provider")
load("//bazel:platform_independent.bzl", "platform_independent")

def _mac_runner_impl(ctx):
    runner = ctx.attr.runner[AppleTestRunnerInfo]
    template = ctx.actions.declare_file(ctx.label.name + ".template.sh")
    ctx.actions.run_shell(
        inputs = [ctx.file._header, runner.test_runner_template],
        outputs = [template],
        command = "cat %s %s > %s" % (
            ctx.file._header.path,
            runner.test_runner_template.path,
            template.path,
        ),
        mnemonic = "MacTestRunnerTemplate",
    )
    return [
        apple_provider.make_apple_test_runner_info(
            execution_environment = runner.execution_environment,
            execution_requirements = runner.execution_requirements,
            test_environment = runner.test_environment,
            test_runner_template = template,
        ),
        DefaultInfo(runfiles = ctx.attr.runner[DefaultInfo].default_runfiles),
    ]

mac_runner = rule(
    implementation = _mac_runner_impl,
    cfg = platform_independent,
    attrs = {
        "runner": attr.label(
            mandatory = True,
            providers = [AppleTestRunnerInfo],
            doc = "rules_apple's iOS runner, which runs the tests.",
        ),
        "_header": attr.label(
            allow_single_file = True,
            default = Label("//bazel/ios:mac-runner-header.sh"),
        ),
    },
)
