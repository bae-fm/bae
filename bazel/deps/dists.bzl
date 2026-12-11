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
    "ffmpeg_linux_aarch64": ("ffmpeg-linux-aarch64.tar.gz", "9945c8f81b369b44638ed2a76bc4f71b1c792eb8375b85b7e7e99d70966e31d0"),
    "ffmpeg_linux_x86_64": ("ffmpeg-linux-x86_64.tar.gz", "7ab717647bf14b36c130d0a24a0163be97c427154eaa79445408b2c2110fab65"),
    "ffmpeg_macos": ("ffmpeg-macos-arm64.tar.gz", "4739a2d3ebbc13e2eb8324a8cf7824d05cb05071d72ed9a27a964c7aa807d779"),
}

# The same for the release scripts/bae-libvips-release names.
LIBVIPS_RELEASE = "v8.18.7-bae4"
LIBVIPS_ARCHIVES = {
    "libvips_android_aarch64": ("libvips-android-aarch64.tar.gz", "7216b199d7edfbc61250a53a2bd10014af2b81e30de3832fa6f96d32b8d45173"),
    "libvips_android_x86_64": ("libvips-android-x86_64.tar.gz", "73f3d927e5f9df67eaef81f92a65936f89c71621dc72306221e0739ab4bc5a38"),
    "libvips_linux_aarch64": ("libvips-linux-aarch64.tar.gz", "9e2ddc1423d4001d8fea38ff38f2267b9b7f136978c8cea068bcca77211d5e1f"),
    "libvips_linux_x86_64": ("libvips-linux-x86_64.tar.gz", "af3f0f9b388491a6606aa5d08bce84d106c3ddb3531f9da096146a608af22549"),
    "libvips_macos": ("libvips-macos-arm64.tar.gz", "cf3850a5e9a2acfe8fd7c89d4abdd9a03af7479d1e930939a9f9a5196a581484"),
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
