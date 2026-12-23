"""What a build of the Android app says of itself: its BuildConfig and its
manifest's version.

A release takes its version, its commit and its reporting settings from
bazel/workspace_status.sh. Every other build has the development ones, and its
compile reads no status file, so it takes its outputs from the cache.
"""

load("//bazel:platform_independent.bzl", "platform_independent")

def _app_identity_impl(ctx):
    config = ctx.actions.declare_file("generated/fm/bae/app/BuildConfig.java")
    manifest = ctx.actions.declare_file("generated/binary/AndroidManifest.xml")
    args = ctx.actions.args()
    args.add("--edition", ctx.attr.edition)
    args.add("--build-config", config)
    args.add("--manifest", manifest)
    inputs = []
    if ctx.attr.debug:
        args.add("--debug")
    if ctx.attr.stamped:
        args.add("--status", ctx.info_file)
        inputs.append(ctx.info_file)
    ctx.actions.run(
        executable = ctx.executable._tool,
        arguments = [args],
        inputs = inputs,
        outputs = [config, manifest],
        mnemonic = "AndroidAppIdentity",
        progress_message = "Writing the app's version and settings for %{label}",
    )
    return [
        DefaultInfo(files = depset([config, manifest])),
        OutputGroupInfo(build_config = depset([config]), manifest = depset([manifest])),
    ]

app_identity = rule(
    implementation = _app_identity_impl,
    cfg = platform_independent,
    attrs = {
        "by_edition": attr.bool(default = True, doc = "The files name the app's edition (bazel/platform_independent.bzl)."),
        "debug": attr.bool(mandatory = True),
        "edition": attr.string(mandatory = True, values = ["bae", "baeium"]),
        "stamped": attr.bool(mandatory = True, doc = "Whether to read the release's stamps."),
        "_tool": attr.label(
            default = "//bazel/android:app_identity",
            executable = True,
            cfg = "exec",
        ),
    },
)
