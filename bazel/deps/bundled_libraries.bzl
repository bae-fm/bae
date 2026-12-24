"""The libraries that bae's apps bundle, with where each one's licence is.

bundled_licenses.bzl writes each app's licenses folder from this table, and the
archive of the source that each release has. scripts/check-bundled-licenses.py
checks a finished app against the table. Python runs this file too, so it stays
valid in both languages.

A row has the library's name, version and licence, and the platforms whose app
has it. `inside` names the library it is compiled into, and `bae_ffmpeg` the
bae-ffmpeg release whose build scripts pin that version. Its licence is in one
of two places among the builds' pinned downloads (dists.bzl):

- `files` of the source archive `archive`, named by their path below its top
  folder. An entry of `files` that is a dict takes the one C comment of the file
  `path` that has the words `comment`.
- `text_file`, a download that is the licence text itself.

`acknowledgment` is a sentence that the licence asks the app's documentation to
have. `patch` is the download that patches an LGPL library's source.
"""

_EVERY_APP = ["macos", "ios", "android", "windows", "linux"]

# The iPhone app has no libvips (core/bae-pictures/build.rs).
_LIBVIPS_APPS = ["macos", "android", "windows", "linux"]

# What bae-ffmpeg compiles into FFmpeg for desktop computers.
_DESKTOP_APPS = ["macos", "windows", "linux"]

_BAE_FFMPEG = "v8.1.2-bae10"

# The download with bae-ffmpeg's build scripts.
BAE_FFMPEG_SCRIPTS = "bae-ffmpeg-%s.tar.gz" % _BAE_FFMPEG

BUNDLED_LIBRARIES = [
    {
        "name": "FFmpeg",
        "version": "8.1.2",
        "licence": "LGPL-2.1-or-later",
        "archive": "ffmpeg-8.1.2.tar.xz",
        "files": ["LICENSE.md", "COPYING.LGPLv2.1"],
        "platforms": _EVERY_APP,
    },
    {
        "name": "LAME",
        "version": "3.100",
        "licence": "LGPL-2.0-or-later",
        "archive": "lame-3.100.tar.gz",
        "files": ["COPYING"],
        "platforms": _DESKTOP_APPS,
        "inside": "FFmpeg",
        "bae_ffmpeg": _BAE_FFMPEG,
    },
    {
        "name": "Opus",
        "version": "1.5.2",
        "licence": "BSD-3-Clause",
        "archive": "opus-1.5.2.tar.gz",
        "files": ["COPYING"],
        "platforms": _DESKTOP_APPS,
        "inside": "FFmpeg",
        "bae_ffmpeg": _BAE_FFMPEG,
    },
    {
        # Linux, macOS and Android have a zlib of their own, which FFmpeg
        # links.
        "name": "zlib",
        "version": "1.3.1",
        "licence": "Zlib",
        "archive": "zlib-1.3.1.tar.gz",
        "files": ["LICENSE"],
        "platforms": ["windows"],
        "inside": "FFmpeg",
        "bae_ffmpeg": _BAE_FFMPEG,
    },
    {
        # The C runtime that llvm-mingw links into each of FFmpeg's DLLs. The
        # version is the mingw-w64 commit that bae-ffmpeg's llvm-mingw builds.
        "name": "MinGW-w64 runtime",
        "version": "c28e9555",
        "licence": "ZPL-2.1, BSD, MIT and others",
        "text_file": "mingw-w64-runtime-c28e9555.txt",
        "platforms": ["windows"],
        "inside": "FFmpeg",
        "bae_ffmpeg": _BAE_FFMPEG,
    },
    {
        "name": "libvips",
        "version": "8.18.7",
        "licence": "LGPL-2.1-or-later",
        "archive": "vips-8.18.7.tar.xz",
        "files": ["LICENSE"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        # libvips compiles its own copy, which has no version number.
        "name": "libnsgif",
        "licence": "MIT",
        "archive": "vips-8.18.7.tar.xz",
        "files": ["libvips/foreign/libnsgif/COPYING"],
        "platforms": _LIBVIPS_APPS,
        "inside": "libvips",
    },
    {
        # libvips reads and writes Radiance's image format with code of
        # Radiance's.
        "name": "Radiance",
        "licence": "Radiance Software License 1.0 and 2.0",
        "archive": "vips-8.18.7.tar.xz",
        "files": [
            {"path": "libvips/colour/float2rad.c", "comment": "The Radiance Software License"},
            {"path": "libvips/foreign/radiance.c", "comment": "The Radiance Software License"},
        ],
        "platforms": _LIBVIPS_APPS,
        "inside": "libvips",
        "acknowledgment": "This product includes Radiance software (http://radsite.lbl.gov/) developed by the Lawrence Berkeley National Laboratory (http://www.lbl.gov/).",
    },
    {
        "name": "GLib",
        "version": "2.90.1",
        "licence": "LGPL-2.1-or-later",
        "archive": "glib-2.90.1.tar.xz",
        "files": ["COPYING"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "PCRE2",
        "version": "10.49",
        "licence": "BSD-3-Clause",
        "archive": "pcre2-10.49.tar.bz2",
        "files": ["LICENCE.md"],
        "platforms": _LIBVIPS_APPS,
        "inside": "GLib",
    },
    {
        "name": "proxy-libintl",
        "version": "0.5",
        "licence": "LGPL-2.0-or-later",
        "archive": "proxy-libintl-0.5.tar.gz",
        "files": ["COPYING"],
        # Linux's glibc has the functions itself.
        "platforms": ["macos", "android", "windows"],
    },
    {
        "name": "libiconv",
        "version": "1.18",
        "licence": "LGPL-2.1-or-later",
        "archive": "libiconv-1.18.tar.gz",
        "files": ["COPYING.LIB"],
        "platforms": ["android"],
    },
    {
        "name": "libexif",
        "version": "0.6.26",
        "licence": "LGPL-2.1-or-later",
        "archive": "libexif-0.6.26.tar.gz",
        "patch": "libexif_0.6.26-1_patch.zip",
        "files": ["COPYING"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "Expat",
        "version": "2.8.5",
        "licence": "MIT",
        "archive": "expat-2.8.5.tar.xz",
        "files": ["COPYING"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "libffi",
        "version": "3.8.0",
        "licence": "MIT",
        "archive": "libffi-3.8.0.tar.gz",
        "files": ["LICENSE"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "Little CMS",
        "version": "2.20",
        "licence": "MIT",
        "archive": "lcms2-2.20.tar.gz",
        "files": ["LICENSE"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "libarchive",
        "version": "3.8.9",
        "licence": "BSD-2-Clause and others",
        "archive": "libarchive-3.8.9.tar.xz",
        "files": ["COPYING"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "libjpeg-turbo",
        "version": "3.2.0",
        "licence": "IJG and BSD-3-Clause",
        "archive": "libjpeg-turbo-3.2.0.tar.gz",
        "files": ["LICENSE.md", "README.ijg"],
        "platforms": _LIBVIPS_APPS,
        "acknowledgment": "This software is based in part on the work of the Independent JPEG Group.",
    },
    {
        "name": "libpng",
        "version": "1.6.59",
        "licence": "libpng-2.0",
        "archive": "libpng-1.6.59.tar.gz",
        "files": ["LICENSE"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "LibTIFF",
        "version": "4.7.2",
        "licence": "libtiff",
        "archive": "tiff-4.7.2.tar.gz",
        "files": ["LICENSE.md"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "libwebp",
        "version": "1.6.0",
        "licence": "BSD-3-Clause",
        "archive": "libwebp-1.6.0.tar.gz",
        "files": ["COPYING", "PATENTS"],
        "platforms": _LIBVIPS_APPS,
    },
    {
        "name": "zlib",
        "version": "1.3.2",
        "licence": "Zlib",
        "archive": "zlib-1.3.2.tar.xz",
        "files": ["LICENSE"],
        "platforms": _LIBVIPS_APPS,
    },
]

# The name of the list of a platform's libraries in its licenses folder.
OVERVIEW = "bundled-libraries.txt"

def text_name(library):
    """The name of the library's licence text in a licenses folder."""
    words = [library["name"].replace(" ", "-")]
    if "version" in library:
        words.append(library["version"])
    return "-".join(words) + ".txt"

def libraries_of(platform):
    """The libraries that the app of `platform` bundles."""
    return [library for library in BUNDLED_LIBRARIES if platform in library["platforms"]]
