"""The native libraries bae's build scripts link: FFmpeg and libvips.

Each comes from a release that a file of scripts/ pins, one archive per
platform, checked against its SHA-256 here: FFmpeg from bae-ffmpeg's
(scripts/bae-ffmpeg-release), and libvips from this repository's
(scripts/bae-libvips-release), which .github/workflows/release-libvips.yml
builds from source.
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

# The same for the release scripts/bae-libvips-release names.
LIBVIPS_RELEASE = "v8.18.7-bae2"
LIBVIPS_ARCHIVES = {
    "libvips_android_aarch64": ("libvips-android-aarch64.tar.gz", "8fe27b9c855cba25cd936f743b18e4aa93fca278de6436d53ba3247846c2b896"),
    "libvips_android_x86_64": ("libvips-android-x86_64.tar.gz", "53f93c4ece17d6a32da175b6b36882bcc245f54a085fc35fc8100a668ec30fff"),
    "libvips_macos": ("libvips-macos-arm64.tar.gz", "a6f68fdbb7dffc99a4e2951917536287f127dbaae8ecaf3c7d01472acdcccf5d"),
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

def _dist_archives(mctx, pin, release, archives, url):
    """Declares one repository for each archive of a release, once the pin file
    names the release whose checksums this file has."""
    pinned = mctx.read(Label(pin)).strip()
    if pinned != release:
        fail("%s names %s, and bazel/deps/dists.bzl has the checksums of %s" % (pin, pinned, release))
    for name, (archive, sha256) in archives.items():
        http_archive(
            name = name,
            build_file_content = DIST_BUILD,
            sha256 = sha256,
            url = url % (release, archive),
        )

def _native_dists_impl(mctx):
    _dist_archives(
        mctx,
        "//scripts:bae-ffmpeg-release",
        FFMPEG_RELEASE,
        FFMPEG_ARCHIVES,
        "https://github.com/bae-fm/bae-ffmpeg/releases/download/%s/%s",
    )
    _dist_archives(
        mctx,
        "//scripts:bae-libvips-release",
        LIBVIPS_RELEASE,
        LIBVIPS_ARCHIVES,
        "https://github.com/bae-fm/bae/releases/download/libvips-%s/%s",
    )
    return mctx.extension_metadata(reproducible = True)

native_dists = module_extension(implementation = _native_dists_impl)
