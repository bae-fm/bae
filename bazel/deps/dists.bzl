"""The native libraries bae's build scripts link: FFmpeg and libvips.

FFmpeg comes from the bae-ffmpeg release that scripts/bae-ffmpeg-release pins,
one archive per platform, checked against FFMPEG_SHA256. libvips has no
release: scripts/build-libvips.sh builds each dist from source into this
machine's libvips store (scripts/prepare-libvips.sh), and each repository here
reads one dist from there by content.
"""

load("@bazel_tools//tools/build_defs/repo:http.bzl", "http_archive")

# The archives of the release scripts/bae-ffmpeg-release names, by the name of
# the repository that unpacks each.
FFMPEG_RELEASE = "v8.1.2-bae8"
FFMPEG_ARCHIVES = {
    "ffmpeg_android_aarch64": ("ffmpeg-android-aarch64.tar.gz", "c1447cc5530af114ee77415ba843f95854daead0ecdff8a56502685e1af76505"),
    "ffmpeg_android_x86_64": ("ffmpeg-android-x86_64.tar.gz", "2c8a294b5da3aa61b99ac81333b83bf0c76c11cae365881a9e3494862222991e"),
    "ffmpeg_ios": ("ffmpeg-ios-arm64.tar.gz", "48baa633e55c80bbd2f0bf6a921a9d1e80af1b313bf905ba135a922c03f972e8"),
    "ffmpeg_ios_sim": ("ffmpeg-ios-sim-arm64.tar.gz", "0c8d8c4f374a0a1beb237b45aa1e6920bba8950b22a47e62eb4a417c48682fd5"),
    "ffmpeg_macos": ("ffmpeg-macos-arm64.tar.gz", "4739a2d3ebbc13e2eb8324a8cf7824d05cb05071d72ed9a27a964c7aa807d779"),
}

# Each libvips repository's dist, relative to the store's folder of the
# release.
LIBVIPS_DISTS = {
    "libvips_android_aarch64": "android/aarch64",
    "libvips_android_x86_64": "android/x86_64",
    "libvips_macos": "dist",
}

# A dist's files, and its dylibs, which the Mac app links and carries in
# Contents/Frameworks under the names they are installed by (@rpath/<name>).
DIST_BUILD = """\
package(default_visibility = ["//visibility:public"])

filegroup(
    name = "all",
    srcs = glob(["include/**", "lib/**"]),
)

filegroup(
    name = "dylibs",
    srcs = glob(["lib/*.dylib"], allow_empty = True),
)

exports_files(glob(["lib/*"], allow_empty = True))
"""

def _libvips_dist_impl(rctx):
    release = rctx.read(rctx.attr._release).strip()
    cache = rctx.getenv("XDG_CACHE_HOME") or (rctx.getenv("HOME") + "/.cache")
    dist = rctx.path("%s/bae-libvips/%s/%s" % (cache, release, rctx.attr.dist))
    if not dist.get_child("VERSION").exists:
        fail("libvips %s has no dist at %s: run scripts/prepare-libvips.sh (the Mac's) or scripts/build-libvips-android.sh (Android's)" % (release, dist))
    for child in dist.readdir():
        rctx.symlink(child, child.basename)
    rctx.file("BUILD.bazel", DIST_BUILD)

libvips_dist = repository_rule(
    implementation = _libvips_dist_impl,
    attrs = {
        "dist": attr.string(mandatory = True),
        "_release": attr.label(default = "//scripts:bae-libvips-release"),
    },
    environ = ["HOME", "XDG_CACHE_HOME"],
)

def _native_dists_impl(mctx):
    release = mctx.read(Label("//scripts:bae-ffmpeg-release")).strip()
    if release != FFMPEG_RELEASE:
        fail("scripts/bae-ffmpeg-release names %s, and bazel/deps/dists.bzl has the checksums of %s" % (release, FFMPEG_RELEASE))
    for name, (archive, sha256) in FFMPEG_ARCHIVES.items():
        http_archive(
            name = name,
            build_file_content = DIST_BUILD,
            sha256 = sha256,
            url = "https://github.com/bae-fm/bae-ffmpeg/releases/download/%s/%s" % (release, archive),
        )
    for name, dist in LIBVIPS_DISTS.items():
        libvips_dist(name = name, dist = dist)
    return mctx.extension_metadata(reproducible = True)

native_dists = module_extension(implementation = _native_dists_impl)
