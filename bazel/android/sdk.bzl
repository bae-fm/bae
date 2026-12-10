"""The Android SDK packages that bae's Gradle build reads, downloaded by checksum.

Every Mac builds against the same files, laid out as an SDK folder
(platforms/android-<api>, build-tools/<version>), so an action's inputs and
command line name no machine's ANDROID_HOME.
"""

def _android_sdk_impl(rctx):
    for package in rctx.attr.packages:
        url, sha256, folder, strip = package.split(" ")
        rctx.download_and_extract(
            url = url,
            sha256 = sha256,
            output = folder,
            stripPrefix = strip,
        )

    # AGP reads an SDK's license hashes only when it would download a missing
    # package; it downloads none here, but a folder without licenses makes it
    # try. The hash is the Android SDK license's, as sdkmanager writes it.
    rctx.file("licenses/android-sdk-license", "\n24333f8a63b6825ea9c5514f83c2829b004d1fee")
    rctx.file("BUILD.bazel", """
filegroup(
    name = "sdk",
    srcs = glob(["**"], exclude = ["BUILD.bazel", "REPO.bazel"]),
    visibility = ["//visibility:public"],
)
""")

android_sdk = repository_rule(
    implementation = _android_sdk_impl,
    attrs = {
        # "<url> <sha256> <folder in the SDK> <prefix to strip>"
        "packages": attr.string_list(mandatory = True),
    },
)
