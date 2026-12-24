"""The native libraries bae's build scripts link: FFmpeg and libvips.

The build checks the SHA-256 of each archive. scripts/bae-ffmpeg-release
pins the bae-ffmpeg release for macOS, iOS, Linux and Windows.
scripts/bae-libvips-release pins the libvips release for macOS and Linux,
which .github/workflows/release-libvips.yml builds from source.

Windows builds libvips with the same pinned sources as Android.
For Android, Bazel builds both from the source archives that
`android_sources` downloads (bazel/deps/android_dists.bzl), and libvips for
Intel Macs too (bazel/deps/macos_dists.bzl). Each app's licence texts of these
libraries come from those archives too (bazel/deps/bundled_licenses.bzl).
`android_sources` also downloads the licence texts that other third-party
packages lack (bazel/deps/third_party_notices.bzl).
"""

load("@bazel_tools//tools/build_defs/repo:http.bzl", "http_archive")

# The archives of the release scripts/bae-ffmpeg-release names, by the name of
# the repository that unpacks each.
FFMPEG_RELEASE = "v8.1.2-bae10"
FFMPEG_ARCHIVES = {
    "ffmpeg_ios": ("ffmpeg-ios-arm64.tar.gz", "8cc70f1eda495bf116fdb46075f9a77aa0fdf04eadbe43aee3c2d13283a1ea43"),
    "ffmpeg_ios_sim": ("ffmpeg-ios-sim-arm64.tar.gz", "1f96d19dfaef34837b9e1698856603435e60dc781dca31d04b4a2ebfcaabbf24"),
    "ffmpeg_linux_aarch64": ("ffmpeg-linux-aarch64.tar.gz", "f803fa1043970c9b25a974dfaafafabcfaf2cd8eb1f8f82339182f72690ae127"),
    "ffmpeg_linux_x86_64": ("ffmpeg-linux-x86_64.tar.gz", "c04c79ac79d48707c9a314837ad8fc9b18f5f1fe45639ebfc379de8425320b8b"),
    "ffmpeg_windows_aarch64": ("ffmpeg-windows-aarch64.zip", "8a64614878f99f00db50a3638de3137493f2a8ded2543d90cec54820428faaa1"),
    "ffmpeg_windows_x86_64": ("ffmpeg-windows-x86_64.zip", "3469a664289f9f670be9e09bddc024af2f5fe4e90e2da9cb747feceb11c7616c"),
    "ffmpeg_macos_x86_64": ("ffmpeg-macos-x86_64.tar.gz", "660005ac234638da63151023af4cd46e6079fba1b4c1055631780aa05cd0f92f"),
    "ffmpeg_macos": ("ffmpeg-macos-arm64.tar.gz", "8d39fa5378abd677736a454807581a9a43fd0b3c7ce1c65cc22879ca6b668525"),
}

# The commit of the release's tag in bae-ffmpeg.
BAE_FFMPEG_COMMIT = "5bca76319167109c6fcc5f5265b7f758d79c4594"

# What Android's FFmpeg builds from in the same release: the source tarball of
# its FFmpeg version, and bae-ffmpeg's script that configures it for Android,
# with the script that checks what the built libraries load, at the commit of
# the release's tag.
FFMPEG_ANDROID_SOURCES = {
    "ffmpeg/ffmpeg-8.1.2.tar.xz": (
        "https://ffmpeg.org/releases/ffmpeg-8.1.2.tar.xz",
        "464beb5e7bf0c311e68b45ae2f04e9cc2af88851abb4082231742a74d97b524c",
    ),
    "ffmpeg/build-android.sh": (
        "https://raw.githubusercontent.com/bae-fm/bae-ffmpeg/%s/build-android.sh" % BAE_FFMPEG_COMMIT,
        "1b3716f784241b355fb6bee36610431ff9f83b5f74b0fc8cf906e16f80ef5c71",
    ),
    "ffmpeg/verify-dist.sh": (
        "https://raw.githubusercontent.com/bae-fm/bae-ffmpeg/%s/verify-dist.sh" % BAE_FFMPEG_COMMIT,
        "d509fd908578d7ba519a86a5573997c8cfb6737703d38d4146fdd5128e5b501c",
    ),
}

# What bae-ffmpeg compiles into FFmpeg in the same release, for the licence
# texts that each app has (bundled_libraries.bzl): the source archives of its
# static libraries, at the versions of its build scripts, the licence of the
# mingw-w64 runtime that its llvm-mingw links into the Windows DLLs, and those
# build scripts, which each release has with the libraries' source.
FFMPEG_LIBRARY_SOURCES = {
    "ffmpeg_libraries/lame-3.100.tar.gz": (
        "https://downloads.sourceforge.net/project/lame/lame/3.100/lame-3.100.tar.gz",
        "ddfe36cab873794038ae2c1210557ad34857a4b6bdc515785d1da9e175b1da1e",
    ),
    "ffmpeg_libraries/opus-1.5.2.tar.gz": (
        "https://downloads.xiph.org/releases/opus/opus-1.5.2.tar.gz",
        "65c1d2f78b9f2fb20082c38cbe47c951ad5839345876e46941612ee87f9a7ce1",
    ),
    "ffmpeg_libraries/zlib-1.3.1.tar.gz": (
        "https://github.com/madler/zlib/releases/download/v1.3.1/zlib-1.3.1.tar.gz",
        "9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23",
    ),
    "ffmpeg_libraries/mingw-w64-runtime-c28e9555.txt": (
        "https://raw.githubusercontent.com/mingw-w64/mingw-w64/c28e9555bb8800c53449f42a465ad9a5676fce88/COPYING.MinGW-w64-runtime/COPYING.MinGW-w64-runtime.txt",
        "1db8da07b436c68833c0673ffee3d9fcb2526047f3820b81661865dfedc79a1f",
    ),
    "ffmpeg_libraries/bae-ffmpeg-%s.tar.gz" % FFMPEG_RELEASE: (
        "https://github.com/bae-fm/bae-ffmpeg/archive/%s.tar.gz" % BAE_FFMPEG_COMMIT,
        "7b24d4bc11ee31b3847adc2faaeadb373ae82b98f4ebf2612ec08d92b4bca78c",
    ),
}

# The same for the release scripts/bae-libvips-release names.
LIBVIPS_RELEASE = "v8.18.7-bae4"
LIBVIPS_ARCHIVES = {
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

# An iPhone dist has a framework of each library in lib/. DIST_BUILD's
# exports_files reaches no file inside one, so each framework's files are a
# filegroup of its own, which //bazel/ios imports.
IOS_FFMPEG_BUILD = DIST_BUILD + """
[
    filegroup(
        name = library + "_framework",
        srcs = glob(["lib/%s.framework/**" % library]),
    )
    for library in ["libavcodec", "libavformat", "libavutil", "libswresample"]
]
"""

def _check_pin(mctx, pin, release):
    pinned = mctx.read(Label(pin)).strip()
    if pinned != release:
        fail("%s names %s, and bazel/deps/dists.bzl has the checksums of %s" % (pin, pinned, release))

def _windows_ffmpeg_impl(rctx):
    # FFmpeg ships its MSVC import libraries beside the DLLs. ffmpeg-sys-next
    # searches lib/, which the archive uses for MinGW import libraries.
    rctx.download_and_extract(
        url = rctx.attr.url,
        sha256 = rctx.attr.sha256,
        rename_files = {
            "bin/%s.lib" % lib: "lib/%s.lib" % lib
            for lib in ["avcodec", "avdevice", "avfilter", "avformat", "avutil", "swresample"]
        },
    )
    rctx.file("BUILD.bazel", DIST_BUILD + """
filegroup(name = "dlls", srcs = glob(["bin/*.dll"]))
""")
    return rctx.repo_metadata(reproducible = True)

_windows_ffmpeg = repository_rule(
    implementation = _windows_ffmpeg_impl,
    attrs = {
        "sha256": attr.string(mandatory = True),
        "url": attr.string(mandatory = True),
    },
)

def _dist_archives(mctx, pin, release, archives, url):
    """Declares one repository for each archive of a release, once the pin file
    names the release whose checksums this file has."""
    _check_pin(mctx, pin, release)
    for name, (archive, sha256) in archives.items():
        if name.startswith("ffmpeg_windows_"):
            _windows_ffmpeg(name = name, sha256 = sha256, url = url % (release, archive))
            continue
        http_archive(
            name = name,
            build_file_content = IOS_FFMPEG_BUILD if name.startswith("ffmpeg_ios") else DIST_BUILD,
            sha256 = sha256,
            url = url % (release, archive),
        )

# The licence texts that third_party_texts.bzl adds to the packages whose own
# files have none, by the name of each download.
_GITHUB_FILES = "https://raw.githubusercontent.com/"
THIRD_PARTY_TEXT_SOURCES = {
    "third_party_texts/accesskit-chromium-c88605b9.txt": (
        _GITHUB_FILES + "AccessKit/accesskit/c88605b96d04431f9c3c792464a0f2f253480e94/LICENSE.chromium",
        "845022e0c1db1abb41a6ba4cd3c4b674ec290f3359d9d3c78ae558d4c0ed9308",
    ),
    "third_party_texts/apache-2.0.txt": (
        "https://www.apache.org/licenses/LICENSE-2.0.txt",
        "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
    ),
    "third_party_texts/harfrust-efdae314.txt": (
        _GITHUB_FILES + "harfbuzz/harfrust/efdae3142ab76a2f1524d72cff9e3dfdc5afd7ca/LICENSE",
        "3a7c3f0b887abb7c638faf022d29257418458614c6724b120ceeffb279f9c7d2",
    ),
    "third_party_texts/libffi-jna-5.15.0.txt": (
        _GITHUB_FILES + "java-native-access/jna/5.15.0/native/libffi/LICENSE",
        "2c9c2acb9743e6b007b91350475308aee44691d96aa20eacef8e199988c8c388",
    ),
    "third_party_texts/objc2-ee9a7ada.txt": (
        _GITHUB_FILES + "madsmtm/objc2/ee9a7ada2131f5944b8750428e265c15632f2a19/LICENSE-MIT.txt",
        "f6a2e783669a0dd7a2c3b8a4f76db40ae49033e66e1bdc30f3aa25fe5577b070",
    ),
    "third_party_texts/libyuv-df421b2d.txt": (
        _GITHUB_FILES + "lemenkov/libyuv/df421b2dbd71fc5705182bcb066590ee47f5f9be/LICENSE",
        "2b2cc1180c7e6988328ad2033b04b80117419db9c4c584918bbb3cfec7e9364f",
    ),
    "third_party_texts/protobuf-v3.22.3.txt": (
        _GITHUB_FILES + "protocolbuffers/protobuf/v3.22.3/LICENSE",
        "6e5e117324afd944dcf67f36cf329843bc1a92229a8cd9bb573d7a83130fea7d",
    ),
    "third_party_texts/sentry-java-8.16.0.txt": (
        _GITHUB_FILES + "getsentry/sentry-java/8.16.0/LICENSE",
        "c90147c075a17f4aecfea27a56510ddf7c76508c8488df533623402008b9d052",
    ),
    "third_party_texts/sentry-native-0.8.4.txt": (
        _GITHUB_FILES + "getsentry/sentry-native/0.8.4/LICENSE",
        "5ef07a3d95f1f779c1597c0fbaecbb7ba242128ff0587ed1e3214c7ac6154523",
    ),
    "third_party_texts/spdx-mit.txt": (
        _GITHUB_FILES + "spdx/license-list-data/v3.27.0/text/MIT.txt",
        "b05785f9f18e6716bab63424b11454513b9943a222595b70411009202fc592b5",
    ),
    "third_party_texts/taffy-d0ab9cf7.txt": (
        _GITHUB_FILES + "DioxusLabs/taffy/d0ab9cf7344d702d2d24774d31e5237bde989c14/LICENSE",
        "f97daf1a0124413dccf399a4e6626b4b74acd05282f80b6d64ac82225650b77a",
    ),
    "third_party_texts/tracelogging-bdd914bd.txt": (
        _GITHUB_FILES + "microsoft/tracelogging/bdd914bd827ff6b9d6d65972d622834fdf04518a/LICENSE",
        "7dc541691bf807a74bf7c1090662712af131571f9be8fb8a6f6c1e6dbfbe2fbb",
    ),
    "third_party_texts/uniffi-af18e4eb.txt": (
        _GITHUB_FILES + "bae-fm/uniffi-rs/af18e4eb66b864e5069ba90363ecdc3764bb7c7a/LICENSE",
        "1f256ecad192880510e84ad60474eab7589218784b9a50bc7ceee34c2b91f1d5",
    ),
    "third_party_texts/velopack-1.2.161.txt": (
        _GITHUB_FILES + "velopack/velopack/1.2.161/LICENSE",
        "91845db83551c877ebbb1118e0fb92e4e527290d23b995c55dcd438b3293943f",
    ),
    "third_party_texts/xim-79288e8e.txt": (
        _GITHUB_FILES + "Riey/xim-rs/79288e8e39c58620da46eb2be632b304e81b05bb/LICENSE",
        "efa1224931b98468f5005f77285457f8d2eab0a77a15941aa10abbab1ae9a74e",
    ),
}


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
    _sources_repository(
        name = "windows_libvips_sources",
        files = _libvips_downloads(mctx, ["ninja-win", "ninja-winarm64"]),
    )
    return mctx.extension_metadata(reproducible = True)

native_dists = module_extension(implementation = _native_dists_impl)

# GNU's server and a mirror of it, which a download tries in turn: each release
# downloads from it, and it does not always answer.
_GNU = "https://ftp.gnu.org/pub/gnu/"
_GNU_MIRROR = "https://mirrors.kernel.org/gnu/"

def _libvips_downloads(mctx, ninjas):
    """The downloads of scripts/build-libvips.sh, with Ninja for the build hosts."""
    downloads = {}
    sources = mctx.path(Label("//scripts:libvips/sources"))
    for line in mctx.read(sources).splitlines():
        if not line or line.startswith("#"):
            continue
        name, filename, sha256, url = line.split(" ")
        if not name.startswith("ninja-") or name in ninjas:
            mirrors = [url.replace(_GNU, _GNU_MIRROR)] if url.startswith(_GNU) else []
            downloads["libvips/" + filename] = ([url] + mirrors, sha256)

    wraps = mctx.path(Label("//scripts:libvips/deps/meson.build")).dirname.get_child("subprojects")
    for wrap in wraps.readdir():
        if not wrap.basename.endswith(".wrap"):
            continue
        fields = {}
        for line in mctx.read(wrap).splitlines():
            if " = " in line:
                key, value = line.split(" = ", 1)
                fields[key] = value
        for kind in ["source", "patch"]:
            if kind + "_url" in fields:
                urls = [fields[kind + "_url"]]
                if kind + "_fallback_url" in fields:
                    urls.append(fields[kind + "_fallback_url"])
                downloads["libvips/wraps/" + fields[kind + "_filename"]] = (urls, fields[kind + "_hash"])
    return {path: " ".join([sha256] + urls) for path, (urls, sha256) in downloads.items()}

def _sources_repository_impl(rctx):
    downloads = []
    for path, entry in rctx.attr.files.items():
        fields = entry.split(" ")
        downloads.append(rctx.download(
            url = fields[1:],
            sha256 = fields[0],
            output = path,
            block = False,
        ))
    for download in downloads:
        download.wait()
    rctx.file("BUILD.bazel", """\
package(default_visibility = ["//visibility:public"])

filegroup(
    name = "ffmpeg",
    srcs = glob(["ffmpeg/*"], allow_empty = True),
)

filegroup(
    name = "ffmpeg_libraries",
    srcs = glob(["ffmpeg_libraries/*"], allow_empty = True),
)

filegroup(
    name = "libvips",
    srcs = glob(["libvips/**"]),
)

filegroup(
    name = "third_party_texts",
    srcs = glob(["third_party_texts/*"], allow_empty = True),
)
""")

    # Every file is a download pinned by its checksum, so Bazel's shared
    # contents cache keeps one copy for every checkout's output base.
    return rctx.repo_metadata(reproducible = True)

_sources_repository = repository_rule(
    implementation = _sources_repository_impl,
    attrs = {
        "files": attr.string_dict(
            mandatory = True,
            doc = "Each file's path to \"<sha256> <url>...\".",
        ),
    },
)

def _android_sources_impl(mctx):
    _check_pin(mctx, "//scripts:bae-ffmpeg-release", FFMPEG_RELEASE)
    files = {
        path: "%s %s" % (sha256, url)
        for path, (url, sha256) in (FFMPEG_ANDROID_SOURCES | FFMPEG_LIBRARY_SOURCES | THIRD_PARTY_TEXT_SOURCES).items()
    }
    files.update(_libvips_downloads(mctx, ["ninja-mac", "ninja-linux"]))
    _sources_repository(name = "android_dist_sources", files = files)
    return mctx.extension_metadata(reproducible = True)

android_sources = module_extension(implementation = _android_sources_impl)
