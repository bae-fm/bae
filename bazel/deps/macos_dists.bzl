"""libvips for Intel Macs, built from its pinned source archives
(`android_sources`, bazel/deps/dists.bzl) with Xcode's compiler: one folder
with include/ and lib/, as the released archives of the other platforms are.

An action reaches no network: everything scripts/build-libvips.sh would
download is an input.
"""

def _macos_libvips_impl(ctx):
    dist = ctx.actions.declare_directory(ctx.label.name)
    sources = ctx.attr._sources[DefaultInfo].files

    # The folder of the downloads, which holds wraps/.
    downloads = [f for f in sources.to_list() if f.dirname.endswith("/libvips")][0].dirname
    python = ctx.attr._python[platform_common.TemplateVariableInfo].variables["PYTHON3"]
    ctx.actions.run(
        executable = "/bin/bash",
        arguments = [ctx.file._script.path, python, downloads, dist.path],
        inputs = depset(
            [ctx.file._script] + ctx.files._build_files,
            transitive = [
                sources,
                ctx.attr._python[DefaultInfo].default_runfiles.files,
            ],
        ),
        outputs = [dist],
        env = {"PATH": "/usr/bin:/bin"},
        mnemonic = "MacNativeDist",
        progress_message = "Building libvips for Intel Macs",
    )
    return [DefaultInfo(files = depset([dist]))]

macos_libvips = rule(
    implementation = _macos_libvips_impl,
    attrs = {
        "_build_files": attr.label(default = "//scripts:libvips_build"),
        "_python": attr.label(
            default = "@rules_python//python:current_py_toolchain",
            cfg = "exec",
        ),
        "_script": attr.label(default = "//bazel/deps:macos_libvips.sh", allow_single_file = True),
        "_sources": attr.label(default = "@android_dist_sources//:libvips"),
    },
    # Xcode's compiler builds it.
    exec_compatible_with = ["@platforms//os:macos"],
)
