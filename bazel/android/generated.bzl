"""Files and folders that a generator writes, such as the theme or the core strings.

The generator writes into a temporary folder, and the rule keeps the files
and folders it names from there: a Kotlin file as a file a compile reads, and
an Android res folder as a folder that a resource step reads whole. Each
output is also an output group, named as the output with "." as "_".
"""

load("//bazel:platform_independent.bzl", "platform_independent")

def _generated_outputs_impl(ctx):
    outputs = []
    groups = {}
    copies = []
    for name, path in ctx.attr.files.items():
        out = ctx.actions.declare_file(name)
        outputs.append(out)
        groups[name.replace(".", "_")] = depset([out])
        copies.append('cp "$work/%s" "%s"' % (path, out.path))
    for name, path in ctx.attr.folders.items():
        out = ctx.actions.declare_directory(name)
        outputs.append(out)
        groups[name.replace(".", "_")] = depset([out])
        copies.append('cp -R "$work/%s/." "%s"' % (path, out.path))
    arguments = [
        ctx.expand_location(argument, ctx.attr.srcs).replace("{out}", "$work")
        for argument in ctx.attr.arguments
    ]
    ctx.actions.run_shell(
        command = "\n".join([
            "set -euo pipefail",
            'work=$(mktemp -d "${TMPDIR:-/tmp}/generated.XXXXXX")',
            "trap 'rm -rf \"$work\"' EXIT",
            '"%s" %s' % (ctx.executable.tool.path, " ".join(['"%s"' % a for a in arguments])),
        ] + copies),
        inputs = ctx.files.srcs,
        tools = [ctx.attr.tool[DefaultInfo].files_to_run],
        outputs = outputs,
        mnemonic = "Generate",
        progress_message = "Generating %{label}",
    )
    return [DefaultInfo(files = depset(outputs)), OutputGroupInfo(**groups)]

generated_outputs = rule(
    implementation = _generated_outputs_impl,
    cfg = platform_independent,
    attrs = {
        "tool": attr.label(mandatory = True, executable = True, cfg = "exec"),
        "arguments": attr.string_list(doc = "$(execpath) expands; {out} is the folder the tool writes into."),
        "srcs": attr.label_list(allow_files = True),
        "files": attr.string_dict(doc = "Output file name: its path in the tool's folder."),
        "folders": attr.string_dict(doc = "Output folder name: its path in the tool's folder."),
    },
)
