"""One ABI's jniLibs folder of the app, as bae-bridge/build-android.sh installs it.

libbae_bridge.so ships stripped, with its debug information split into
debug-symbols/<abi>/libbae_bridge.so.debug for symbolicating native crashes
(ndk-stack --sym), and the FFmpeg and libvips shared libraries it loads ship
beside it.
"""

def _android_jni_libs_impl(ctx):
    tools = ctx.files._ndk_binaries
    objcopy = [f for f in tools if f.path.endswith("/bin/llvm-objcopy")][0]
    strip = [f for f in tools if f.path.endswith("/bin/llvm-strip")][0]
    folder = ctx.actions.declare_directory("jniLibs/" + ctx.attr.abi)
    symbols = ctx.actions.declare_file("debug-symbols/%s/libbae_bridge.so.debug" % ctx.attr.abi)
    libraries = [
        f
        for f in ctx.files.libraries
        if f.extension == "so" and f.dirname.endswith("/lib")
    ]
    ctx.actions.run_shell(
        inputs = [ctx.file.bridge] + libraries,
        tools = [objcopy, strip],
        outputs = [folder, symbols],
        command = """
set -euo pipefail
"$1" --only-keep-debug "$3" "$5"
"$2" --strip-all -o "$4/libbae_bridge.so" "$3"
"$1" --add-gnu-debuglink="$5" "$4/libbae_bridge.so"
folder=$4
shift 5
cp "$@" "$folder/"
""",
        arguments = [objcopy.path, strip.path, ctx.file.bridge.path, folder.path, symbols.path] + [f.path for f in libraries],
        mnemonic = "AndroidJniLibs",
        progress_message = "Assembling the %s jniLibs" % ctx.attr.abi,
    )
    return [
        DefaultInfo(files = depset([folder])),
        OutputGroupInfo(debug_symbols = depset([symbols])),
    ]

android_jni_libs = rule(
    implementation = _android_jni_libs_impl,
    attrs = {
        "abi": attr.string(mandatory = True),
        "bridge": attr.label(mandatory = True, allow_single_file = [".so"]),
        "libraries": attr.label_list(
            allow_files = True,
            doc = "The dists whose lib/*.so ship beside the bridge.",
        ),
        "_ndk_binaries": attr.label(
            default = "//bazel/android:ndk_binaries",
            cfg = "exec",
        ),
    },
    # The step runs on the platform of the Android toolchain, which
    # //bazel/android:android_exec selects, as the NDK's tools do.
    toolchains = ["@rules_android//toolchains/android:toolchain_type"],
)
