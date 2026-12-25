"""What packaging adds to a Linux or Windows release, which no dependency graph of
bae's shows. vpk adds these programs: to a Linux AppImage, Velopack's updater
(usr/bin/UpdateNix) and the AppImage runtime at the start of the file; to the
Windows installer and portable zip, Velopack's updater (Update.exe), its
installer (Setup.exe) and its launcher (<edition>.exe). Each has code compiled
into it, and on Linux fonts too.

apps/bae-gpui/release/BUILD.bazel makes each part's notice from these tables,
scripts/check-bundled-licenses.py fails a release whose notices lack one, and
scripts/check-appimage-runtime.py fails a release whose image has another
runtime. The crates of Velopack's programs are in velopack_linux_crates.txt and
velopack_windows_crates.txt. A release's source archive of its LGPL libraries
has APPIMAGE_SOURCES (bundled_licenses.bzl).

Bazel reads this file and Python runs it, so it stays valid in both languages.

For another version of vpk, read its programs again: the rows below, the
runtime's checksums, and the two lists of crates.
"""

# The version of vpk that .github/actions/install-vpk installs, which is also
# the tag of Velopack's source that the updater is built from. The download of
# Velopack's crates fails when the action installs another (dists.bzl).
VPK_VERSION = "1.2.161"

# The commit of github.com/AppImage/type2-runtime that vpk's runtime is built
# from, and the SHA-256 of the runtime for each CPU.
_RUNTIME_COMMIT = "3d17002ee2a519a288e28aeb7bc41af5f5adaf4e"

APPIMAGE_RUNTIME_SHA256 = {
    "arm64": "7f27a8c15bf20a2e46342ea4a977047a69d8b4d64a123fe0b5e23b20fd290c85",
    "x64": "a2419dce47568395ae79c01ffa9a5a341dd339581352ff104d073527543177e5",
}

# The source that a release has for libfuse, the runtime's library under the
# LGPL: libfuse's archive, and the runtime's source, which has the patch of
# libfuse and the scripts that build both.
APPIMAGE_SOURCES = {
    "fuse-3.15.0.tar.xz": (
        "https://github.com/libfuse/libfuse/releases/download/fuse-3.15.0/fuse-3.15.0.tar.xz",
        "70589cfd5e1cff7ccd6ac91c86c01be340b227285c5e200baa284e401eea2ca0",
    ),
    "type2-runtime-%s.tar.gz" % _RUNTIME_COMMIT: (
        "https://github.com/AppImage/type2-runtime/archive/%s.tar.gz" % _RUNTIME_COMMIT,
        "5203c9ddb7742cac607060662c58d22102c1e5cc5c0e8e503d174d49a4cc9be6",
    ),
}

# Google's code, which Velopack's source has a copy of
# (src/bins/src/shared/fastzip), and its updater and installer contain.
_RIPUNZIP = dict(
    target = "ripunzip_notice",
    name = "ripunzip",
    version = "",
    licence = "Apache-2.0 OR MIT",
    source = "https://github.com/google/ripunzip",
    texts = ["apache-2.0.txt"],
    copyright = "Copyright 2022 Google LLC",
)

# Each part's notice: the target that states it, what the notices say of it, and
# its texts, which are downloads (`texts`, dists.bzl) or files of this repo
# (`files`). `copyright` is for a part whose texts lack its copyright notice.
APPIMAGE_PARTS = [
    dict(
        target = "velopack_updater_notice",
        name = "Velopack updater",
        version = VPK_VERSION,
        licence = "MIT",
        source = "https://github.com/velopack/velopack/tree/" + VPK_VERSION,
        texts = ["velopack-1.2.161.txt"],
    ),
    _RIPUNZIP,
    # The fonts that two of the updater's crates embed, without their licences:
    # sctk-adwaita and xdialog.
    dict(
        target = "cantarell_notice",
        name = "Cantarell",
        version = "0.0.5",
        licence = "OFL-1.1",
        source = "https://gitlab.gnome.org/GNOME/cantarell-fonts",
        texts = ["cantarell-0.0.5.txt"],
    ),
    dict(
        target = "ubuntu_font_notice",
        name = "Ubuntu",
        version = "0.83",
        licence = "Ubuntu-font-1.0",
        source = "https://design.ubuntu.com/font",
        texts = ["ubuntu-font-1.0.txt"],
        copyright = "Copyright 2011 Canonical Ltd.",
    ),
    dict(
        target = "appimage_runtime_notice",
        name = "AppImage runtime",
        version = _RUNTIME_COMMIT[:7],
        licence = "MIT",
        source = "https://github.com/AppImage/type2-runtime/tree/" + _RUNTIME_COMMIT,
        texts = ["appimage-runtime-3d17002.txt"],
    ),
    dict(
        target = "libfuse_notice",
        name = "libfuse",
        version = "3.15.0",
        licence = "LGPL-2.1-only",
        source = "https://github.com/libfuse/libfuse",
        texts = ["libfuse-3.15.0.txt"],
    ),
    dict(
        target = "squashfuse_notice",
        name = "squashfuse",
        version = "0.5.2",
        licence = "BSD-2-Clause",
        source = "https://github.com/vasi/squashfuse",
        texts = ["squashfuse-0.5.2.txt"],
    ),
    dict(
        target = "zstandard_notice",
        name = "Zstandard",
        version = "1.5.6",
        licence = "BSD-3-Clause",
        source = "https://github.com/facebook/zstd",
        texts = ["zstd-1.5.6.txt"],
    ),
    dict(
        target = "zlib_notice",
        name = "zlib",
        version = "1.3.1",
        licence = "Zlib",
        source = "https://github.com/madler/zlib",
        texts = ["zlib-1.3.1.txt"],
    ),
    dict(
        target = "mimalloc_notice",
        name = "mimalloc",
        version = "2.1.7",
        licence = "MIT",
        source = "https://github.com/microsoft/mimalloc",
        texts = ["mimalloc-2.1.7.txt"],
    ),
    # Both programs contain musl, of versions that need not agree.
    dict(
        target = "musl_notice",
        name = "musl",
        version = "",
        licence = "MIT",
        source = "https://musl.libc.org",
        texts = ["musl-1.2.5.txt"],
    ),
]

WINDOWS_PARTS = [
    dict(
        target = "velopack_windows_notice",
        name = "Velopack installer, launcher and updater",
        version = VPK_VERSION,
        licence = "MIT",
        source = "https://github.com/velopack/velopack/tree/" + VPK_VERSION,
        texts = ["velopack-1.2.161.txt"],
    ),
    _RIPUNZIP,
    # Microsoft's WebView2LoaderStatic.lib, which the crate webview2-com-sys has
    # and Velopack's installer and updater link. The crate has no text of its
    # licence, and the file here is the SDK's licence as nuget.org shows it for
    # this version.
    dict(
        target = "webview2_loader_notice",
        name = "Microsoft WebView2 loader",
        version = "1.0.3800.47",
        licence = "BSD-3-Clause",
        source = "https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47",
        files = ["//bazel/deps:webview2_loader_license.txt"],
    ),
]
