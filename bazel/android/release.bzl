"""The Android app as the release ships it.

A release target is an APK of one edition for one CPU, built in the release's
configuration: the edition (`bae` or `baeium`), the kind `release`, the CPU and
the release's compiler settings (bazel/release.bzl). The app it names runs R8
and the resource shrinker, since it names R8 rules.
"""

load("@rules_android//providers:providers.bzl", "ApkInfo", "ProguardMappingInfo")
load("//bazel:release.bzl", "EDITION", "KIND", "RELEASE_INPUTS", "RELEASE_OUTPUTS", "release_settings")

_PLATFORMS = "//command_line_option:android_platforms"

_CPUS = {
    "arm64": Label("//bazel/platforms:android_arm64"),
    "x86_64": Label("//bazel/platforms:android_x86_64"),
}

def _release_transition_impl(settings, attr):
    return release_settings(settings) | {
        EDITION: attr.edition,
        KIND: "release",
        _PLATFORMS: [str(_CPUS[attr.cpu])],
    }

_release_transition = transition(
    implementation = _release_transition_impl,
    inputs = RELEASE_INPUTS,
    outputs = RELEASE_OUTPUTS + [EDITION, KIND, _PLATFORMS],
)

def _release_apk_impl(ctx):
    app = ctx.attr.app[0]
    apk = ctx.actions.declare_file(ctx.label.name + ".apk")
    ctx.actions.run(
        executable = ctx.executable._compress_native_libs,
        arguments = [app[ApkInfo].unsigned_apk.path, apk.path],
        inputs = [app[ApkInfo].unsigned_apk],
        outputs = [apk],
        mnemonic = "CompressNativeLibs",
        progress_message = "Compressing the native libraries of %{label}",
    )
    mapping = ctx.actions.declare_file(ctx.label.name + "_symbols/mapping.txt")
    ctx.actions.symlink(output = mapping, target_file = app[ProguardMappingInfo].proguard_mapping)
    bridge = ctx.actions.declare_file(ctx.label.name + "_symbols/libbae_bridge.so")
    ctx.actions.symlink(output = bridge, target_file = ctx.file.bridge)
    return [
        DefaultInfo(files = depset([apk])),
        OutputGroupInfo(symbols = depset([mapping, bridge])),
    ]

release_apk = rule(
    doc = """The APK of `app` as the release ships `edition` for phones of one
`cpu`, which the release workflow aligns and signs. The `symbols` output group
has what reads the APK's crashes: the names that R8 changed, and the bridge
with its symbols and line tables.

Each CPU has an APK of its own. One for both would hold the bridge, FFmpeg and
libvips twice, and they are most of the APK. The APK compresses them, which
nearly halves the download, and Android unpacks them when it installs the
app.""",
    implementation = _release_apk_impl,
    attrs = {
        "app": attr.label(
            mandatory = True,
            providers = [ApkInfo, ProguardMappingInfo],
            cfg = _release_transition,
        ),
        "bridge": attr.label(
            mandatory = True,
            allow_single_file = [".so"],
            cfg = _release_transition,
            doc = "The bridge that `app` packages, before its symbols are stripped.",
        ),
        "cpu": attr.string(mandatory = True, values = _CPUS.keys()),
        "edition": attr.string(mandatory = True, values = ["bae", "baeium"]),
        "_compress_native_libs": attr.label(
            default = "//bazel/android:compress_native_libs",
            executable = True,
            cfg = "exec",
        ),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
