"""The Android SDK packages that bae's Android build reads, downloaded by checksum.

Every Mac builds against the same files, laid out as an SDK folder
(platforms/android-<api>, build-tools/<version>), so an action's inputs and
command line name no machine's ANDROID_HOME. The repository's BUILD file is
rules_android's SDK template, which declares the SDK's tools and
`:sdk`, the android_sdk that bazel/android's toolchain names.
"""

def _android_sdk_impl(rctx):
    api_levels = []
    for package in rctx.attr.packages:
        url, sha256, folder, strip = package.split(" ")
        rctx.download_and_extract(
            url = url,
            sha256 = sha256,
            output = folder,
            stripPrefix = strip,
        )
        if folder.startswith("platforms/android-"):
            api_levels.append(folder[len("platforms/android-"):])
    if len(api_levels) != 1:
        fail("expected one platform package, found %s" % api_levels)
    if not rctx.path("build-tools/" + rctx.attr.build_tools).exists:
        fail("no package holds build-tools/" + rctx.attr.build_tools)
    rctx.template(
        "BUILD.bazel",
        Label("@rules_android//rules/android_sdk_repository:template.bzl"),
        substitutions = {
            "__repository_name__": rctx.name,
            "__build_tools_version__": rctx.attr.build_tools,
            "__build_tools_directory__": rctx.attr.build_tools,
            "__api_levels__": '"%s"' % api_levels[0],
            "__default_api_level__": api_levels[0],
            "__system_image_dirs__": "",
        },
    )

android_sdk = repository_rule(
    implementation = _android_sdk_impl,
    attrs = {
        # "<url> <sha256> <folder in the SDK> <prefix to strip>"
        "packages": attr.string_list(mandatory = True),
        "build_tools": attr.string(mandatory = True, doc = "The version of the build-tools package."),
    },
)
