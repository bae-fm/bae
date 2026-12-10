"""A folder that a generator writes, such as the theme or the core strings."""

def _generated_folder_impl(ctx):
    out = ctx.actions.declare_directory(ctx.attr.folder)
    arguments = [
        ctx.expand_location(argument, ctx.attr.srcs).replace("{out}", out.path)
        for argument in ctx.attr.arguments
    ]
    ctx.actions.run(
        executable = ctx.executable.tool,
        arguments = arguments,
        inputs = ctx.files.srcs,
        outputs = [out],
        mnemonic = "GenerateFolder",
        progress_message = "Generating %{output}",
    )
    return [DefaultInfo(files = depset([out]))]

generated_folder = rule(
    implementation = _generated_folder_impl,
    attrs = {
        "tool": attr.label(mandatory = True, executable = True, cfg = "exec"),
        "arguments": attr.string_list(doc = "$(execpath) expands; {out} is the folder."),
        "srcs": attr.label_list(allow_files = True),
        "folder": attr.string(mandatory = True, doc = "The output folder's name."),
    },
)
