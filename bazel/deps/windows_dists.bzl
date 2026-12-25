"""Windows SDK and LLVM inputs and the native Windows build of libvips."""

def _windows_tools_impl(rctx):
    # Mac cquery expands the SDK tools' execpaths. Declare their outputs
    # for analysis but refuse to build them outside a Windows runner.
    if not rctx.os.name.startswith("windows"):
        rctx.file("BUILD.bazel", """\
genrule(
    name = "sdk",
    outs = ["fxc.exe", "rc.exe", "rcdll.dll", "clang-cl.exe", "libclang.dll", "headers"],
    cmd = "echo 'Build MSVC targets on a Windows runner.' >&2 && exit 1",
    visibility = ["//visibility:public"],
)
""")
        return

    # The hosted image supplies the SDK and LLVM. Declare the compiler and
    # headers as build script inputs so an image change affects the disk cache.
    rctx.symlink(rctx.getenv("BAE_FXC"), "fxc.exe")
    # The resource compiler loads its DLL from beside itself.
    rc = rctx.path(rctx.getenv("BAE_RC"))
    rctx.symlink(rc, "rc.exe")
    rctx.symlink(rc.dirname.get_child("rcdll.dll"), "rcdll.dll")
    rctx.symlink(rctx.getenv("BAE_CLANG_CL"), "clang-cl.exe")
    rctx.symlink(rctx.getenv("BAE_LIBCLANG"), "libclang.dll")
    rctx.symlink(rctx.getenv("BAE_CLANG_RESOURCE_DIR"), "resource")
    rctx.file("BUILD.bazel", """\
package(default_visibility = ["//visibility:public"])
exports_files(["fxc.exe", "rc.exe", "rcdll.dll", "clang-cl.exe", "libclang.dll"])
filegroup(name = "headers", srcs = glob(["resource/include/**"]))
""")

windows_tools = repository_rule(
    implementation = _windows_tools_impl,
    local = True,
)

def _windows_libvips_impl(ctx):
    dist = ctx.actions.declare_directory(ctx.label.name)
    downloads = ctx.attr._sources[DefaultInfo].files
    directory = [f.dirname for f in downloads.to_list() if f.dirname.endswith("/libvips")][0]
    ctx.actions.run(
        executable = "C:/Windows/System32/cmd.exe",
        arguments = [
            "/D",
            "/C",
            ctx.file._cmd.path.replace("/", "\\"),
            ctx.attr.cpu,
            directory,
            dist.path,
        ],
        inputs = depset(
            [ctx.file._cmd, ctx.file._bash] + ctx.files._recipe,
            transitive = [downloads],
        ),
        outputs = [dist],
        use_default_shell_env = True,
        mnemonic = "WindowsLibvips",
        progress_message = "Building libvips for Windows %s" % ctx.attr.cpu,
    )
    return [DefaultInfo(files = depset([dist]))]

windows_libvips = rule(
    implementation = _windows_libvips_impl,
    attrs = {
        "cpu": attr.string(mandatory = True, values = ["aarch64", "x86_64"]),
        "_bash": attr.label(default = "//bazel/deps:windows_libvips.sh", allow_single_file = True),
        "_cmd": attr.label(default = "//bazel/deps:windows_libvips.cmd", allow_single_file = True),
        "_recipe": attr.label(default = "//scripts:libvips_build"),
        "_sources": attr.label(default = "@windows_libvips_sources//:libvips"),
    },
)
