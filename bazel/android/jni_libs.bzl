"""One ABI's jniLibs folder of the app, as bae-bridge/build-android.sh installs it.

libbae_bridge.so ships stripped, and the FFmpeg and libvips shared libraries it
loads ship beside it. The unstripped bridge (//bazel/bridge) names the
functions of a native crash (ndk-stack --sym).
"""

load("//bazel:platform_independent.bzl", "platform_independent")

def _android_jni_libs_impl(ctx):
    strip = [f for f in ctx.files._ndk_binaries if f.path.endswith("/bin/llvm-strip")][0]
    # Two targets of one ABI have a bridge each, so the folder has the target's name.
    folder = ctx.actions.declare_directory(ctx.label.name + "/" + ctx.attr.abi)
    ctx.actions.run_shell(
        inputs = [ctx.file.bridge] + ctx.files.libraries,
        tools = [strip],
        outputs = [folder],
        command = """
set -euo pipefail
"$1" --strip-all -o "$3/libbae_bridge.so" "$2"
folder=$3
shift 3
for dist in "$@"; do
    cp "$dist"/lib/*.so "$folder/"
done
""",
        arguments = [strip.path, ctx.file.bridge.path, folder.path] + [f.path for f in ctx.files.libraries],
        mnemonic = "AndroidJniLibs",
        progress_message = "Assembling the %s jniLibs" % ctx.attr.abi,
    )
    return [DefaultInfo(files = depset([folder]))]

android_jni_libs = rule(
    implementation = _android_jni_libs_impl,
    cfg = platform_independent,
    attrs = {
        "abi": attr.string(mandatory = True),
        "by_edition": attr.bool(default = True, doc = "The bridge differs by the app's edition (bazel/platform_independent.bzl)."),
        "bridge": attr.label(mandatory = True, allow_single_file = [".so"]),
        "libraries": attr.label_list(
            allow_files = True,
            doc = "The dists' folders, whose lib/*.so ship beside the bridge.",
        ),
        "_ndk_binaries": attr.label(
            default = "//bazel/android:ndk_binaries",
            cfg = "exec",
        ),
    },
    # The step runs on the platform of Android's build, as the NDK's tools do.
    toolchains = ["//bazel/android:build_platform_type"],
)
