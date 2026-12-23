"""Install the generated Swift bindings for the selected Mac bridge."""

load("//bazel:platform_independent.bzl", "platform_independent")

def _macos_swift_bindings_impl(ctx):
    files = []
    for source in ctx.files.srcs:
        # The bridge configuration selects the API that each source declares.
        output = ctx.actions.declare_file("%s/%s/%s" % (
            ctx.label.name,
            ctx.attr.bridge_config,
            source.basename,
        ))
        ctx.actions.run(
            executable = ctx.file._installer,
            arguments = ["macos", source.path, output.path],
            inputs = [source],
            outputs = [output],
            mnemonic = "InstallSwiftBindings",
        )
        files.append(output)
    return [DefaultInfo(files = depset(files))]

macos_swift_bindings = rule(
    implementation = _macos_swift_bindings_impl,
    cfg = platform_independent,
    attrs = {
        "by_edition": attr.bool(default = True, doc = "Read by the transition: the bindings differ by edition."),
        "bridge_config": attr.string(mandatory = True),
        "srcs": attr.label_list(allow_files = [".swift"], mandatory = True),
        "_installer": attr.label(
            allow_single_file = True,
            default = "//bae-bridge:install-swift-bindings.sh",
            cfg = "exec",
        ),
    },
)
