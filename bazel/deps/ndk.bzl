"""The Android NDK that apps/bae-android/gradle.properties pins, as rules_android_ndk's
C toolchain for Android at the app's minSdk (apps/bae-android/toolchain.sh): the
Mac's, from its SDK, and the x86-64 box's, downloaded. Each also gives the
NDK's libclang and its headers to bindgen (MODULE.bazel), and its make to the
builds of FFmpeg and libvips."""

# The Linux x86-64 release of each NDK version that gradle.properties may pin.
LINUX_NDKS = {
    "29.0.14206865": {
        "sha256": "4abbbcdc842f3d4879206e9695d52709603e52dd68d3c1fff04b3b5e7a308ecf",
        "strip_prefix": "android-ndk-r29",
        "url": "https://dl.google.com/android/repository/android-ndk-r29-linux.zip",
    },
}

def _property(text, name):
    for line in text.splitlines():
        if line.startswith("bae.%s=" % name):
            return line.split("=", 1)[1].strip()
    fail("bae.%s is not set in apps/bae-android/gradle.properties" % name)

def _android_ndk_impl(mctx):
    # bae-android is the Android lane's folder, not a package of this build.
    root = mctx.path(Label("//:MODULE.bazel")).dirname
    properties = mctx.read(root.get_child("apps").get_child("bae-android").get_child("gradle.properties"))
    version = _property(properties, "ndkVersion")
    api_level = int(_property(properties, "minSdk"))
    sdk = mctx.getenv("ANDROID_HOME") or mctx.getenv("ANDROID_SDK_ROOT") or (mctx.getenv("HOME") + "/Library/Android/sdk")
    android_ndk_repository(
        name = "androidndk",
        path = "%s/ndk/%s" % (sdk, version),
        host = "darwin-x86_64",
        api_level = api_level,
    )
    linux = LINUX_NDKS[version]
    android_ndk_repository(
        name = "androidndk_linux",
        url = linux["url"],
        sha256 = linux["sha256"],
        strip_prefix = linux["strip_prefix"],
        host = "linux-x86_64",
        api_level = api_level,
    )
    return mctx.extension_metadata(reproducible = True)

android_ndk = module_extension(
    implementation = _android_ndk_impl,
    environ = ["ANDROID_HOME", "ANDROID_SDK_ROOT", "HOME"],
)

# What bindgen reads of the NDK's clang folder: its libclang, and clang's own
# headers, which MODULE.bazel names with -resource-dir.
_BINDGEN_FILES = """
filegroup(
    name = "bindgen_libclang",
    srcs = ["lib/libclang{extension}"],
)

filegroup(
    name = "bindgen_headers",
    srcs = glob(["lib/clang/*/include/**"]),
)
"""

def _android_ndk_repository_impl(rctx):
    # rules_android_ndk's repository takes the NDK of the machine that fetches
    # it and runs its clang. This one writes the same BUILD files for the NDK
    # of <host>, which may be one this Mac cannot run, from a local path or a
    # download.
    clang = "toolchains/llvm/prebuilt/" + rctx.attr.host
    sysroot = clang + "/sysroot"
    make = "prebuilt/%s/bin/make" % rctx.attr.host
    if rctx.attr.path:
        ndk = rctx.path(rctx.attr.path)

        # A partial tree of links, so that no BUILD file lands in the SDK.
        for entry in ndk.get_child(clang).readdir():
            if entry.basename != "sysroot":
                rctx.symlink(entry, clang + "/" + entry.basename)
        for entry in ndk.get_child(sysroot).readdir():
            rctx.symlink(entry, sysroot + "/" + entry.basename)
        rctx.symlink(ndk.get_child("sources"), "sources")
        rctx.symlink(ndk.get_child("sources"), "ndk/sources")
        rctx.symlink(ndk.get_child(make), make)
    else:
        rctx.download_and_extract(
            url = rctx.attr.url,
            sha256 = rctx.attr.sha256,
            stripPrefix = rctx.attr.strip_prefix,
        )
        rctx.symlink("sources", "ndk/sources")
    resource_folders = rctx.path(clang + "/lib/clang").readdir()
    if len(resource_folders) != 1:
        fail("the NDK's clang has %d resource folders, not one" % len(resource_folders))
    rctx.template("BUILD.bazel", rctx.attr._template_ndk_root, {"{clang_directory}": clang})

    # The NDK's make, which builds FFmpeg and libvips
    # (bazel/deps/android_dists.bzl).
    rctx.file("BUILD.bazel", rctx.read("BUILD.bazel") + 'exports_files(["%s"])\n' % make)
    rctx.template("target_systems.bzl", rctx.attr._template_target_systems, {})
    rctx.template(clang + "/BUILD.bazel", rctx.attr._template_ndk_clang, {
        "{repository_name}": rctx.attr._template_ndk_root.repo_name,
        "{api_level}": str(rctx.attr.api_level),
        "{clang_resource_directory}": "lib/clang/" + resource_folders[0].basename,
        "{sysroot_directory}": sysroot,
        "{executable_extension}": "",
    })
    darwin = rctx.attr.host.startswith("darwin")
    rctx.file(
        clang + "/BUILD.bazel",
        rctx.read(clang + "/BUILD.bazel") + _BINDGEN_FILES.format(
            extension = ".dylib" if darwin else ".so",
        ),
    )
    rctx.template(sysroot + "/BUILD.bazel", rctx.attr._template_ndk_sysroot, {
        "{api_level}": str(rctx.attr.api_level),
    })

    # A downloaded NDK is pinned by its checksum, so Bazel's shared contents
    # cache keeps one copy for every checkout's output base. The links to this
    # Mac's SDK depend on that folder, so that repository stays per checkout.
    return rctx.repo_metadata(reproducible = not rctx.attr.path)

android_ndk_repository = repository_rule(
    implementation = _android_ndk_repository_impl,
    attrs = {
        "path": attr.string(doc = "The NDK's folder on this Mac, or none to download it."),
        "url": attr.string(),
        "sha256": attr.string(),
        "strip_prefix": attr.string(),
        "host": attr.string(mandatory = True, doc = "The NDK's prebuilt folder: the platform its tools run on."),
        "api_level": attr.int(mandatory = True),
        "_template_ndk_root": attr.label(default = "@rules_android_ndk//:BUILD.ndk_root.tpl"),
        "_template_target_systems": attr.label(default = "@rules_android_ndk//:target_systems.bzl.tpl"),
        "_template_ndk_clang": attr.label(default = "@rules_android_ndk//:BUILD.ndk_clang.tpl"),
        "_template_ndk_sysroot": attr.label(default = "@rules_android_ndk//:BUILD.ndk_sysroot.tpl"),
    },
)
