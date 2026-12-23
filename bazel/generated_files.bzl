"""The files that a shell command writes, made once for every platform.

As Bazel's genrule, with the same `cmd`, for a command that writes the same
files for each platform. A genrule takes the configuration of the target that
uses its files, so the Mac app, the iPhone app and a test on Linux would each
run it. A command whose files differ by platform stays a genrule.
"""

load(":platform_independent.bzl", "platform_independent")

def _generated_files_impl(ctx):
    outputs = ctx.outputs.outs
    folder = "/".join([part for part in [
        ctx.bin_dir.path,
        ctx.label.workspace_root,
        ctx.label.package,
    ] if part])
    variables = {
        "@D": outputs[0].dirname if len(outputs) == 1 else folder,
        "RULEDIR": folder,
        "SRCS": " ".join([file.path for file in ctx.files.srcs]),
    }
    if len(outputs) == 1:
        variables["@"] = outputs[0].path
    if len(ctx.files.srcs) == 1:
        variables["<"] = ctx.files.srcs[0].path
    command = ctx.expand_make_variables(
        "cmd",
        ctx.expand_location(ctx.attr.cmd, ctx.attr.srcs + ctx.attr.tools),
        variables,
    )
    ctx.actions.run_shell(
        command = "set -euo pipefail\n" + command,
        inputs = ctx.files.srcs,
        tools = [tool[DefaultInfo].files_to_run for tool in ctx.attr.tools] + ctx.files.tools,
        outputs = outputs,
        mnemonic = "GenerateFiles",
        progress_message = "Generating %{label}",
        use_default_shell_env = True,
    )
    return [DefaultInfo(files = depset(outputs), runfiles = ctx.runfiles(outputs))]

generated_files = rule(
    implementation = _generated_files_impl,
    cfg = platform_independent,
    attrs = {
        "by_edition": attr.bool(
            doc = "Whether the files differ by the Mac app's edition and kind, as the bridge's bindings do.",
        ),
        "cmd": attr.string(mandatory = True, doc = "The command, as genrule's cmd."),
        "outs": attr.output_list(mandatory = True),
        "srcs": attr.label_list(allow_files = True),
        "tools": attr.label_list(allow_files = True, cfg = "exec"),
    },
)
