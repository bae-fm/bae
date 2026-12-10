"""A Python script with its arguments, as one executable that takes none."""

load("@bazel_skylib//lib:shell.bzl", "shell")

def _python_step_impl(ctx):
    out = ctx.actions.declare_file(ctx.label.name + ".sh")
    words = [ctx.file.script.short_path] + ctx.attr.arguments
    ctx.actions.write(
        out,
        "#!/bin/bash\nexec python3 " + " ".join([shell.quote(w) for w in words]) + "\n",
        is_executable = True,
    )
    return [DefaultInfo(
        executable = out,
        runfiles = ctx.runfiles(files = [ctx.file.script]),
    )]

python_step = rule(
    doc = """Runs `script` with `arguments` through the python3 on PATH, from the
folder of a test's runfiles: the step that rules_apple's macOS test runner runs
before or after xcodebuild (its pre_action and post_action), which it runs with
no arguments.""",
    implementation = _python_step_impl,
    attrs = {
        "arguments": attr.string_list(),
        "script": attr.label(allow_single_file = [".py"], mandatory = True),
    },
    executable = True,
)
