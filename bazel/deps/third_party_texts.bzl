"""The licences and texts of the third-party code whose packages state none, and
which of a package's files are licence texts.

third_party_notices.bzl reads this file at analysis, write_third_party_notices.py
runs it with Python, so it stays valid in both languages.

A row adds to the texts of its packages' own files:

- `texts`: downloads in third_party_texts/ (dists.bzl).
- `texts_of`: the own texts of the crate it names.
- `authors`: the MIT text under a copyright line made from the `authors` of the
  crate's Cargo.toml.
- `apache`: the Apache License 2.0.

A crate's row states the versions it was read for, and the build fails on a row
whose package has another version.
"""

# The standard texts that a row or the writer adds.
APACHE_TEXT = "apache-2.0.txt"
MIT_TEXT = "spdx-mit.txt"

_LICENCE_WORDS = ["LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE", "PATENTS"]

# Folders of a package whose files are not in the app.
_SKIPPED_FOLDERS = ["tests", "examples", ".github"]

# The endings of code and settings, whose names can have a licence word, such as
# `license.rs`.
_CODE_ENDINGS = (
    ".bat",
    ".c",
    ".cc",
    ".class",
    ".cmake",
    ".cpp",
    ".go",
    ".h",
    ".hpp",
    ".in",
    ".java",
    ".js",
    ".json",
    ".kt",
    ".lock",
    ".m",
    ".ps1",
    ".py",
    ".rb",
    ".rs",
    ".sh",
    ".swift",
    ".toml",
    ".ts",
    ".xml",
    ".yaml",
    ".yml",
)

def is_licence_file(path):
    """Whether the file at `path`, below its package's folder, is a licence text
    or a notice."""
    parts = path.split("/")
    for folder in parts[:-1]:
        if folder in _SKIPPED_FOLDERS:
            return False
    name = parts[-1].upper()
    for word in _LICENCE_WORDS:
        if word in name:
            return not parts[-1].lower().endswith(_CODE_ENDINGS)
    return False

_OBJC2 = {"texts": ["objc2-ee9a7ada.txt"]}
_ACCESSKIT = {"apache": True, "texts": ["accesskit-chromium-c88605b9.txt"]}
_TRACELOGGING = {"versions": ["1.2.4"], "texts": ["tracelogging-bdd914bd.txt"]}
_UNIFFI_REVISION = "6b785f1e07cf1492f0fe99db0bba89f51d8fed56"
_UNIFFI = {
    "versions": ["0.32.2"],
    "revision": _UNIFFI_REVISION,
    "texts": ["uniffi-6b785f1e.txt"],
}
_XIM = {"versions": ["0.3.0"], "texts": ["xim-79288e8e.txt"]}

CRATE_ROWS = {
    "accesskit": dict(_ACCESSKIT, versions = ["0.24.1"]),
    "accesskit_atspi_common": dict(_ACCESSKIT, versions = ["0.19.1"]),
    "accesskit_consumer": dict(_ACCESSKIT, versions = ["0.38.0"]),
    "accesskit_macos": dict(_ACCESSKIT, versions = ["0.26.3"]),
    "accesskit_unix": dict(_ACCESSKIT, versions = ["0.22.1"]),
    "accesskit_windows": dict(_ACCESSKIT, versions = ["0.34.0"]),
    "block2": dict(_OBJC2, versions = ["0.5.1", "0.6.2"]),
    "ffmpeg-sys-next": {"versions": ["8.1.0"], "texts_of": "ffmpeg-next"},
    "drm-fourcc": {"versions": ["2.2.0"], "authors": True},
    "harfrust": {"versions": ["0.5.2", "0.12.0"], "texts": ["harfrust-efdae314.txt"]},
    "jittered-fractional-indexing": {"versions": ["0.1.3"], "texts": ["spdx-cc0-1.0.txt"]},
    "mina_core": {"versions": ["0.1.0"], "texts": ["mina-14cb3d05.txt"]},
    "objc2": dict(_OBJC2, versions = ["0.5.3", "0.6.5"]),
    "objc2-encode": dict(_OBJC2, versions = ["4.1.0"]),
    "objc2-foundation": dict(_OBJC2, versions = ["0.2.2", "0.3.2"]),
    "seahash": {"versions": ["4.1.0"], "authors": True},
    "taffy": {"versions": ["0.16.1"], "texts": ["taffy-d0ab9cf7.txt"]},
    "tracelogging": _TRACELOGGING,
    "tracelogging_dynamic": _TRACELOGGING,
    "uniffi": _UNIFFI,
    "uniffi_bindgen": _UNIFFI,
    "uniffi_core": _UNIFFI,
    "uniffi_meta": _UNIFFI,
    "uniffi_parse_rs": _UNIFFI,
    "uniffi_pipeline": _UNIFFI,
    "uniffi_udl": _UNIFFI,
    "v4l2-sys-mit": {"versions": ["0.3.0"], "authors": True},
    "velopack": {"versions": ["1.2.161"], "texts": ["velopack-1.2.161.txt"]},
    # Its x64/ and arm64/ folders have Microsoft's WebView2 loader, whose
    # notice and version are in packaging_parts.bzl.
    "webview2-com-sys": {"versions": ["0.39.1"], "texts": ["webview2-rs-edc2caf8.txt"]},
    "zed-xim-ctext": _XIM,
    "zed-xim-parser": _XIM,
}

# The licence of each Maven library, by the longest of these that starts its
# `group:artifact`. `source` is for a library whose target has no `maven_url`.
_APACHE = {"licence": "Apache-2.0"}
MAVEN_ROWS = {
    "androidx.": _APACHE,
    # The libyuv that its native library compiles in, whose text its archive
    # lacks.
    "androidx.camera:camera-core": {
        "licence": "Apache-2.0 AND BSD-3-Clause",
        "texts": ["libyuv-df421b2d.txt"],
    },
    "androidx.glance:glance-appwidget-external-protobuf": {
        "licence": "BSD-3-Clause",
        "texts": ["protobuf-v3.22.3.txt"],
    },
    "com.google.android.gms:": {"licence": "Android Software Development Kit License"},
    "com.google.auto.value:": _APACHE,
    "com.google.code.findbugs:": _APACHE,
    "com.google.code.gson:": _APACHE,
    "com.google.errorprone:": _APACHE,
    "com.google.guava:": _APACHE,
    "com.google.j2objc:": _APACHE,
    "com.google.zxing:": _APACHE,
    "com.squareup.": _APACHE,
    "io.sentry:": {"licence": "MIT", "texts": ["sentry-java-8.16.0.txt"]},
    "io.sentry:sentry-native-ndk": {
        # libunwindstack, which it compiles in, is under Apache-2.0.
        "licence": "MIT AND Apache-2.0",
        "apache": True,
        "texts": ["sentry-native-0.8.4.txt"],
    },
    "javax.inject:": _APACHE,
    "net.java.dev.jna:": {
        "licence": "Apache-2.0 OR LGPL-2.1-or-later",
        "apache": True,
        # The libffi that JNA's native library links.
        "texts": ["libffi-jna-5.15.0.txt"],
        "source": "https://github.com/java-native-access/jna",
    },
    "org.jetbrains": _APACHE,
    "org.jspecify:": _APACHE,
    "org.rustls:": {
        "licence": "Apache-2.0 OR MIT",
        "source": "https://github.com/bae-fm/rustls-platform-verifier",
    },
    "sh.calvin.reorderable:": _APACHE,
}

# The licence of each Swift package, by its repository's name after `swiftpkg_`.
SWIFT_LICENCES = {
    "sentry_cocoa": "MIT",
    "sparkle": "MIT",
    "swift_collections": "Apache-2.0",
}

# The licence and source of each font file that the GPUI app embeds, by its
# name without the style and the extension.
FONTS = {
    "DroidSansMono": ("Apache-2.0", "https://android.googlesource.com/platform/frameworks/base/+/master/data/fonts/"),
    "InterVariable": ("OFL-1.1", "https://github.com/rsms/inter"),
    "NotoSansArabic": ("OFL-1.1", "https://github.com/notofonts/arabic"),
    "NotoSansHebrew": ("OFL-1.1", "https://github.com/notofonts/hebrew"),
    "NotoSansJP": ("OFL-1.1", "https://github.com/notofonts/noto-cjk"),
    "NotoSansKR": ("OFL-1.1", "https://github.com/notofonts/noto-cjk"),
    "NotoSansSC": ("OFL-1.1", "https://github.com/notofonts/noto-cjk"),
    "NotoSansTC": ("OFL-1.1", "https://github.com/notofonts/noto-cjk"),
}
