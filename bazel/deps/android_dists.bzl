"""FFmpeg and libvips for Android, built from their pinned source archives
(`android_sources`, bazel/deps/dists.bzl) with the NDK: each dist is one folder
with include/ and lib/, as the released archives of the other platforms are.

FFmpeg's build is bae-ffmpeg's build-android.sh, which configures the LGPL
libraries, and libvips' is scripts/build-libvips.sh. An action reaches no
network: everything the two scripts would download is an input.
"""

_ANDROID_TOOLCHAIN = "@rules_android//toolchains/android:toolchain_type"

# What both builds run besides their sources: the NDK, its make, a C compiler
# for the programs a build runs where it builds, and Python, all of the
# platform that runs Android's build.
_TOOL_ATTRS = {
    "_host_cc": attr.label(
        default = "//bazel/android:host_cc",
        allow_single_file = True,
        cfg = "exec",
    ),
    "_host_cc_files": attr.label(
        default = "//bazel/android:host_cc_files",
        cfg = "exec",
    ),
    "_ndk": attr.label(
        default = "//bazel/android:ndk_all_files",
        cfg = "exec",
    ),
    "_ndk_make": attr.label(
        default = "//bazel/android:ndk_make",
        allow_single_file = True,
        cfg = "exec",
    ),
    "_python": attr.label(
        default = "@rules_python//python:current_py_toolchain",
        cfg = "exec",
    ),
}

def _build_dist(ctx, script, sources, inputs, outputs, arguments, message):
    python = ctx.attr._python[platform_common.TemplateVariableInfo].variables["PYTHON3"]
    ctx.actions.run(
        executable = "/bin/bash",
        arguments = [
            script.path,
            ctx.file._host_cc.path,
            ctx.file._ndk_make.path,
            python,
        ] + arguments,
        inputs = depset(
            [script, ctx.file._android_env, ctx.file._ndk_make] + inputs,
            transitive = [
                sources,
                ctx.attr._ndk[DefaultInfo].files,
                ctx.attr._host_cc_files[DefaultInfo].files,
                ctx.attr._python[DefaultInfo].default_runfiles.files,
            ],
        ),
        tools = [ctx.file._host_cc],
        outputs = outputs,
        env = {"PATH": "/usr/bin:/bin"},
        mnemonic = "AndroidNativeDist",
        progress_message = message,
        toolchain = _ANDROID_TOOLCHAIN,
    )

def _android_ffmpeg_impl(ctx):
    aarch64 = ctx.actions.declare_directory(ctx.label.name + "/aarch64")
    x86_64 = ctx.actions.declare_directory(ctx.label.name + "/x86_64")
    sources = ctx.attr._sources[DefaultInfo].files
    tarball = [f for f in sources.to_list() if f.basename.endswith(".tar.xz")][0]
    _build_dist(
        ctx,
        script = ctx.file._script,
        sources = sources,
        inputs = [],
        outputs = [aarch64, x86_64],
        arguments = [tarball.path, aarch64.path, x86_64.path],
        message = "Building FFmpeg for Android",
    )
    return [
        DefaultInfo(files = depset([aarch64, x86_64])),
        OutputGroupInfo(aarch64 = depset([aarch64]), x86_64 = depset([x86_64])),
    ]

# One action builds both ABIs, as build-android.sh does; each is an output
# group.
android_ffmpeg = rule(
    implementation = _android_ffmpeg_impl,
    attrs = _TOOL_ATTRS | {
        "_android_env": attr.label(default = "//bazel/deps:android_env.sh", allow_single_file = True),
        "_script": attr.label(default = "//bazel/deps:android_ffmpeg.sh", allow_single_file = True),
        "_sources": attr.label(default = "@android_dist_sources//:ffmpeg"),
    },
    toolchains = [_ANDROID_TOOLCHAIN],
)

def _android_libvips_impl(ctx):
    dist = ctx.actions.declare_directory(ctx.label.name)
    sources = ctx.attr._sources[DefaultInfo].files

    # The folder of the downloads, which holds wraps/.
    downloads = [f for f in sources.to_list() if f.dirname.endswith("/libvips")][0].dirname
    _build_dist(
        ctx,
        script = ctx.file._script,
        sources = sources,
        inputs = ctx.files._build_files,
        outputs = [dist],
        arguments = [downloads, ctx.attr.abi, dist.path],
        message = "Building libvips for Android %s" % ctx.attr.abi,
    )
    return [DefaultInfo(files = depset([dist]))]

android_libvips = rule(
    implementation = _android_libvips_impl,
    attrs = _TOOL_ATTRS | {
        "abi": attr.string(mandatory = True, values = ["aarch64", "x86_64"]),
        "_android_env": attr.label(default = "//bazel/deps:android_env.sh", allow_single_file = True),
        "_build_files": attr.label_list(
            default = [
                "//apps/bae-android:gradle.properties",
                "//apps/bae-android:toolchain.sh",
                "//scripts:libvips_build",
            ],
            allow_files = True,
        ),
        "_script": attr.label(default = "//bazel/deps:android_libvips.sh", allow_single_file = True),
        "_sources": attr.label(default = "@android_dist_sources//:libvips"),
    },
    toolchains = [_ANDROID_TOOLCHAIN],
)

def _android_dist_impl(ctx):
    if ctx.attr.output_group:
        return [DefaultInfo(files = getattr(ctx.attr.dist[OutputGroupInfo], ctx.attr.output_group))]
    return [DefaultInfo(files = ctx.attr.dist[DefaultInfo].files)]

# A dist as the targets that link or package it name it. It takes the build in
# the exec configuration, which is the same for every target platform and
# configuration that asks, so each dist builds once.
android_dist = rule(
    implementation = _android_dist_impl,
    attrs = {
        "dist": attr.label(mandatory = True, cfg = "exec"),
        "output_group": attr.string(),
    },
    # Selects the platform of Android's build as the exec platform.
    toolchains = [_ANDROID_TOOLCHAIN],
)
