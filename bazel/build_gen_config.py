"""bae's workspace as coven's tools/bazel-build-gen/gen.py builds it (the names
gen.py's Settings lists), which //tools/bazel-gen:gen runs. gen.py defines
Config, Variant, HOST and ROOT.

Each configuration is one cargo selection: `dev` is every target of the
workspace on the Mac, `dev_baeium` the same with baeium's bridge features,
`gpui_windows` the Windows GNU compile check, `dev_windows` and
`dev_windows_baeium` the native tests, `windows` and `windows_baeium`
the two editions of the native program,
`app_lint` its libraries and binaries as the apps' releases build them, and each bridge configuration is the
`cargo rustc -p bae-bridge` selection of one app's bridge (bazel/bridge sets
//bazel/config:bridge to it).

Third-party crates come from four crate_universe repositories, each reading a
manifest the generator writes, which names every third-party crate of its
configurations with the features cargo turned on, per target triple. `crates`
(bazel/dev-crates/Cargo.toml) serves the development and check configurations,
`app_lint` and the phone host's configurations. `crates_bridge`
(bazel/bridge-crates/Cargo.toml) serves the other bridge configurations, so a release's own crates take no
feature that only the workspace's tests turn on. `crates_mac`
(bazel/mac-crates/Cargo.toml) serves `macos_opt`, the local releases of the Mac
app and of the GPUI app on a Mac: a crate that both use has the features that
either turns on, so that bae's crates, which depend on it, compile once for the
two, and the releases that ship take none of them. `crates_motion`
(bazel/motion-crates/Cargo.toml) serves the motion recorder. `crates`
also has every configuration's build tools (the proc macros, the build
scripts' dependencies and the crates below them), each with the features that
any configuration turns on, and the others take their tools from it, so
that tests and app builds compile each tool once.
"""

import json
import tomllib
from functools import cache
from pathlib import Path

# Each member crate's manifest, by the crate's name.
_MANIFESTS = {
    manifest["package"]["name"]: (member, manifest)
    for member, manifest in (
        (member, tomllib.loads((ROOT / member / "Cargo.toml").read_text()))  # noqa: F821
        for member in tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["members"]  # noqa: F821
    )
}

# Each member crate's features, which the configurations' selections name.
_FEATURES = {name: manifest.get("features", {}) for name, (_, manifest) in _MANIFESTS.items()}


def _workspace(wanted):
    """cargo's selection of every member, with each feature `wanted` takes."""
    features = [
        f"{name}/{feature}"
        for name, features in sorted(_FEATURES.items())
        for feature in sorted(features)
        if wanted(name, feature)
    ]
    return ["--workspace", "--features", ",".join(features)]


def _dev_feature(name, feature):
    """Select features for development builds and tests."""
    return (
        feature in ("test-utils", "test-instrumentation")
        or (name == "bae-gpui-services" and feature == "oauth-providers")
        or (name == "bae-cast" and feature == "discovery-test")
        or (name == "bae-bridge" and feature != "default")
        or (name.startswith("bae-gpui") and feature == "dev-reset")
    )


def _baeium_dev_feature(name, feature):
    """Select baeium's bridge features and identify the GPUI edition."""
    if name == "bae-bridge":
        return feature in ("test-utils", "cast")
    if name == "bae-gpui":
        return feature == "baeium"
    if name == "bae-gpui-services":
        return feature == "test-utils"
    # baeium's bridge has no dev reset.
    return feature != "dev-reset" and _dev_feature(name, feature)


# The universe of the bridge configurations that take no third-party crate's
# test feature.
_SHIPPING = {"universe": "crates_bridge", "universe_folder": "bazel/bridge-crates"}


def _bridge(name, triples, features, source, profile="debug", **more):
    """The configuration of one app's bridge. `source` names it in the generated
    files: the script that runs its cargo command, or the app that Bazel alone
    builds it for."""
    return Config(  # noqa: F821
        name,
        triples,
        ["-p", "bae-bridge", "--features", features],
        what=f"{source}, {profile}",
        **more,
    )


# Cargo must give workspace members the same dependencies on both CPUs
# for them to share a configuration. The generator checks this and resolves
# third-party dependencies separately for each triple.
_WINDOWS = ["aarch64-pc-windows-msvc", "x86_64-pc-windows-msvc"]

# The Macs the release ships for: this one's CPU first, and Intel's.
_MACS = [HOST, "x86_64-apple-darwin"]  # noqa: F821

_LINUX = ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"]

# The bridge's features in each edition of the Mac release: no dev-reset, and
# the baeium edition has neither OAuth nor CloudKit.
_MAC_RELEASES = {
    "macos_release": "oauth-providers,cloudkit,cast",
    "macos_baeium_release": "cast",
}

CONFIGS = [
    # Every member's targets with the features the commit hook and CI lint and
    # test them with: each member's test features and every feature of
    # bae-bridge.
    Config(  # noqa: F821
        "dev",
        [HOST],  # noqa: F821
        _workspace(_dev_feature),
        edges="normal,build,dev",
        universe_folder="bazel/dev-crates",
        what="every target of the workspace on this Mac",
    ),
    # `dev` with bae-bridge's `cast` alone, the features of baeium's apps (the
    # release gate runs the crates' tests with them), and its test features.
    Config(  # noqa: F821
        "dev_baeium",
        [HOST],  # noqa: F821
        _workspace(_baeium_dev_feature),
        edges="normal,build,dev",
        tests=True,
        what="every target of the workspace on this Mac, with baeium's bridge features",
    ),
    # `dev` for Linux, where a build under --config=box runs, its tests among
    # them: cargo builds some members differently there (the Mac's frameworks
    # are no dependencies), so Linux is a configuration of its own. Its
    # third-party crates come from `crates`, as `dev`'s do.
    Config(  # noqa: F821
        "dev_linux",
        ["x86_64-unknown-linux-gnu"],
        _workspace(_dev_feature),
        edges="normal,build,dev",
        tests=True,
        what="every target of the workspace, for the Linux workers",
    ),
    Config(  # noqa: F821
        "gpui_windows",
        ["x86_64-pc-windows-gnu"],
        ["-p", "bae-gpui", "-p", "bae-bridge", "--features", "bae-gpui-services/oauth-providers,bae-bridge/cast"],
        what="the Windows GNU compile check on Linux",
    ),
    Config(  # noqa: F821
        "dev_windows",
        _WINDOWS,
        _workspace(_dev_feature),
        edges="normal,build,dev",
        tests=True,
        what="the Windows workspace tests for bae",
    ),
    Config(  # noqa: F821
        "dev_windows_baeium",
        _WINDOWS,
        _workspace(_baeium_dev_feature),
        edges="normal,build,dev",
        tests=True,
        what="the Windows workspace tests for baeium",
    ),
    Config(  # noqa: F821
        "windows",
        _WINDOWS,
        ["-p", "bae-gpui", "-p", "bae-bridge", "--features", "bae-gpui-services/oauth-providers,bae-bridge/cast"],
        what="bae for Windows",
        **_SHIPPING,
    ),
    Config(  # noqa: F821
        "windows_baeium",
        _WINDOWS,
        ["-p", "bae-gpui", "-p", "bae-bridge", "--features", "bae-gpui/baeium,bae-bridge/cast"],
        what="baeium for Windows",
        **_SHIPPING,
    ),
    # The GPUI program as a Linux release ships it, one for each edition: no
    # crate has a test feature, and baeium has no OAuth.
    *[
        Config(  # noqa: F821
            name,
            _LINUX,
            ["-p", "bae-gpui", "-p", "bae-bridge", "--features", features],
            what=f"the GPUI program that a Linux release ships, {edition}",
            **_SHIPPING,
        )
        for name, edition, features in [
            ("gpui_linux_release", "bae", "bae-gpui-services/oauth-providers,bae-bridge/cast"),
            ("gpui_linux_baeium_release", "baeium", "bae-gpui/baeium,bae-bridge/cast"),
        ]
    ],
    # Frame capture has its own GPUI and renderer crates. The ordinary app
    # and frozen shots share the development graph without the profiler.
    *[
        Config(  # noqa: F821
            f"gpui_motion_{platform}",
            [triple],
            ["-p", "bae-gpui-motion", "-p", "bae-bridge", "--features", "bae-gpui-motion/recorder,bae-bridge/cast"],
            universe="crates_motion",
            universe_folder="bazel/motion-crates",
            what=f"the GPUI motion recorder for {platform}",
        )
        for platform, triple in [
            ("linux", "x86_64-unknown-linux-gnu"),
            ("windows", "x86_64-pc-windows-gnu"),
        ]
    ],
    # The Mac and iPhone bridges, then as an optimized build (`-c opt`) makes
    # them (`--release`), without the in-memory keychain that only a debug
    # build adds. The Mac debug bridge uses the development dependency set
    # for coven's in-memory keychain. The optimized Mac configuration also
    # builds the GPUI app's program (//apps/bae-gpui/mac:app), with the same
    # features of bae's crates.
    _bridge("macos", [HOST], "oauth-providers,cloudkit,cast,dev-reset,test-keyring,test-hooks", "the Mac app's bridge"),  # noqa: F821
    Config(  # noqa: F821
        "macos_opt",
        [HOST],  # noqa: F821
        [
            "-p",
            "bae-bridge",
            "-p",
            "bae-gpui",
            "--features",
            "bae-bridge/oauth-providers,bae-bridge/cloudkit,bae-bridge/cast,bae-bridge/dev-reset,bae-gpui/dev-reset,bae-gpui-services/oauth-providers",
        ],
        universe="crates_mac",
        universe_folder="bazel/mac-crates",
        what="the local releases of the Mac app and of the GPUI app on a Mac",
    ),
    # The Mac app as the release ships it, one bridge for each edition
    # (//apps/bae-macos/bae:bae_release_prod and :baeium_release_prod, and the
    # quick _local targets).
    *[
        _bridge(name, _MACS, features, "the Mac app's bridge", "release", **_SHIPPING)  # noqa: F821
        for name, features in _MAC_RELEASES.items()
    ],
    # The same features in an unoptimized build, whose exports and strings
    # //bazel/macos:release_exports_test and the Mac app's string checks read.
    # They depend on bae's features and on no third-party crate's, so these take
    # their crates from `crates`, as `macos` does, and compile none of their own.
    *[
        _bridge(f"{name}_exports", [HOST], features, "the Mac app's bridge", "the release's exports")  # noqa: F821
        for name, features in _MAC_RELEASES.items()
    ],
    _bridge(
        "ios",
        ["aarch64-apple-ios", "aarch64-apple-ios-sim"],
        "oauth-providers,cloudkit,cast,test-keyring,test-hooks",
        "the iPhone app's bridge",
        **_SHIPPING,
    ),
    _bridge(
        "ios_opt",
        ["aarch64-apple-ios", "aarch64-apple-ios-sim"],
        "oauth-providers,cloudkit,cast",
        "the iPhone app's bridge",
        "release",
        **_SHIPPING,
    ),
    _bridge("android", ["aarch64-linux-android", "x86_64-linux-android"], "oauth-providers,cast,test-hooks", "bae-bridge/build-android.sh", **_SHIPPING),
    _bridge("android_opt", ["aarch64-linux-android", "x86_64-linux-android"], "oauth-providers,cast", "bae-bridge/build-android.sh", "release", **_SHIPPING),
    # baeium's APK, whose bridge has no OAuth sign-in.
    _bridge("android_baeium_opt", ["aarch64-linux-android", "x86_64-linux-android"], "cast", "bae-bridge/build-android.sh", "release", **_SHIPPING),
    # The Android app's host tests load this one and no app ships it, so it
    # takes its third-party crates from `crates`, where coven has `test-utils`:
    # its libraries keep their storage in memory. The shipping bridges' crates
    # stay without that feature.
    _bridge("phone_host", [HOST], "oauth-providers,cast,memory-storage,test-hooks", "bae-bridge/build-android-host.sh", cfgs=["bae_phone"]),  # noqa: F821
    # `phone_host` for Linux, where the box runs the Android app's host tests
    # under --config=box: its third-party crates for Linux, as `dev_linux`'s.
    _bridge(
        "phone_host_linux",
        ["x86_64-unknown-linux-gnu"],
        "oauth-providers,cast,memory-storage,test-hooks",
        "bae-bridge/build-android-host.sh",
        cfgs=["bae_phone"],
    ),
    # The WebAssembly modules of the catalog service and the relay
    # (bazel/catalog_service.bzl).
    Config(  # noqa: F821
        "worker",
        ["wasm32-unknown-unknown"],
        ["-p", "bae-catalog-worker", "-p", "bae-relay-worker"],
        what="the Workers of the catalog service and the relay",
    ),
    # Every member's libraries and binaries with the bridge features an app
    # release turns on: all but those that only Debug builds add. cargo turns
    # on what they imply.
    Config(  # noqa: F821
        "app_lint",
        [HOST],  # noqa: F821
        _workspace(
            lambda name, feature: name == "bae-bridge" and feature not in ("default", "test-keyring", "memory-storage", "dev-reset", "test-hooks")
        ),
        what="the workspace's libraries and binaries as the apps' releases build them",
    ),
]

# The x86-64 box compiles Android's bridge crates under
# //bazel/android:android_exec=linux, so the bridge's proc macros and build
# dependencies build for it too.
# The Windows runners compile their own build scripts and proc macros.
EXEC_TRIPLES = ["x86_64-unknown-linux-gnu", *_WINDOWS]

# rust_test as the BUILD files call it, which shards the test targets that take
# longer than their time limit on one core.
RUST_TEST_LOAD = "//bazel:rust_test.bzl"

# The generator's doctests and binaries' tests: bae builds neither.
DOC_TESTS = False
BINARY_TESTS = False
# bae lists its packages itself, with the kinds of file each holds
# (tools/bazel-gen/check_packages.py).
PACKAGE_LIST = False

# The schema files of each crate, which the build steps read.
CRATE_FILEGROUPS = """
filegroup(
    name = "schema_files",
    srcs = glob(["schema.toml", "**/*.sql"], allow_empty = True),
)
"""

# The files a build script reads, by the build dependency that reads them: a
# build script reads only its build.rs, as a Bazel input, and these, which
# become its script_only_data. The fragments step reads the crate's Rust
# sources and, as the schema manifest step does, the library's schema files and
# the domains' homes; bae-desktop-cfg reads only the environment.
BUILD_DEPENDENCY_DATA = {
    "bae-fragments-build": ['glob(["**/*.rs"])', '["//:schema_inputs"]'],
    "bae-schema-manifest": ['["//:schema_inputs"]'],
}
# The schema manifest step's generated code includes the crate's schema files.
BUILD_DEPENDENCY_COMPILE_DATA = {
    "bae-schema-manifest": [":schema_files"],
}

# Build script environment that a member crate's script needs beyond cargo's,
# as Starlark expressions.
_LIBVIPS = "$${pwd}/external/+native_dists+libvips_"
# Bazel builds libvips from source on Windows, for Android and for Intel Macs, and
# rules_rust makes the $(execpath) absolute.
_BUILT_LIBVIPS = "$(execpath //bazel/deps:libvips)"
BUILD_SCRIPT_ENV = {
    "bae-gpui-bae-kit": json.dumps({
        "BAE_GPUI_STRINGS": "$(execpath :desktop_strings)",
    }),
    "bae-gpui-services": json.dumps({
        "BAE_GPUI_TEXT_DETECTION": "$(execpath @gpui_artwork_text_detection//file)",
        "BAE_GPUI_TEXT_RECOGNITION": "$(execpath @gpui_artwork_text_recognition//file)",
    }),
    "bae-pictures": "select({"
    + '"//bazel/platforms:is_android_arm64": {"LIBVIPS_DIR": "%s"}, ' % _BUILT_LIBVIPS
    + '"//bazel/platforms:is_android_x86_64": {"LIBVIPS_DIR": "%s"}, ' % _BUILT_LIBVIPS
    + '"@rules_cc//cc/private/toolchain:msvc": {"LIBVIPS_DIR": "%s"}, ' % _BUILT_LIBVIPS
    + '"//bazel/platforms:is_linux_aarch64": {"LIBVIPS_DIR": "%slinux_aarch64"}, ' % _LIBVIPS
    + '"//bazel/platforms:is_linux_x86_64": {"LIBVIPS_DIR": "%slinux_x86_64"}, ' % _LIBVIPS
    + '"//bazel/platforms:is_macos_x86_64": {"LIBVIPS_DIR": "%s"}, ' % _BUILT_LIBVIPS
    + '"@rules_rust//rust/platform:x86_64-pc-windows-gnu": {"LIBVIPS_DIR": "%slinux_x86_64"}, ' % _LIBVIPS
    + '"//conditions:default": {"LIBVIPS_DIR": "%smacos"}})' % _LIBVIPS,
}
# gpui_platform_apple's build script compiles GPUI's Metal shaders with xcrun,
# which no build dependency of it shows: it runs on a Mac. On Linux its main is
# compiled out, and it would exit with no shaders.
BUILD_SCRIPTS_WITH_C_TOOLS = ["gpui_platform_apple"]
BUILD_SCRIPT_DATA = {
    "bae-gpui-bae-kit": json.dumps([":desktop_strings"]),
    "bae-gpui-services": json.dumps([
        "@gpui_artwork_text_detection//file",
        "@gpui_artwork_text_recognition//file",
    ]),
    "bae-pictures": '["//bazel/deps:libvips"]',
}

# The cores a workspace crate's compiles ask the NativeLink workers for
# (exec property cpu_count), for the crates whose
# rustc runs on more than one; every other action asks for the default, one.
# crate_universe gives a third-party crate's library no exec_properties, so
# the table names only workspace crates.
CPU_COUNT = {
    "bae-import-tables": {"lib": 2, "unit_tests": 2},
}

# What every member crate compiles with besides: what the typed lints read.
MEMBER_RUSTC = ("//bazel:member_rustc.bzl", "MEMBER_RUSTC_FLAGS", "MEMBER_RUSTC_ENV")
MEMBER_RUSTC_FLAGS = {
    "bae-bridge": ("//bazel:member_rustc.bzl", "BRIDGE_RUSTC_FLAGS"),
    "bae-gpui": ("//bazel:member_rustc.bzl", "GPUI_RUSTC_FLAGS"),
}

# The test runner loads FFmpeg and libvips from the test's runfiles
# (bazel/rust_test.bzl).
TEST_DATA_ALL = [
    "//bazel/deps:ffmpeg",
    "//bazel/deps:libvips",
    # The workspace's root manifest, which bae-util's test_files reads to find
    # the repo's root.
    "//:Cargo.toml",
]

# A test reads the files of its own crate and of the member crates it uses,
# from its runfiles, where CARGO_MANIFEST_DIR names its crate's folder.
# Tests that read more name it here.

def _forwards_test_utils(name):
    """The crates whose `test-utils` feature `name`'s turns on, `name` included."""
    reached = {name}
    pending = [name]
    while pending:
        for entry in _FEATURES[pending.pop()].get("test-utils", []):
            crate, _, feature = entry.partition("/")
            if feature == "test-utils" and crate in _MANIFESTS and crate not in reached:
                reached.add(crate)
                pending.append(crate)
    return reached


def _fixture_data(crate):
    """The files of the fixture crate that a test of `crate` reaches through the
    `test-utils` features of the crates it uses, which the test's data does not
    already name for the crate's direct dependencies."""
    manifest = _MANIFESTS[crate][1]
    direct = {
        name
        for section in ("dependencies", "dev-dependencies", "build-dependencies")
        for name in manifest.get(section, {})
    }
    reached = set()
    for name in direct & _MANIFESTS.keys():
        reached |= _forwards_test_utils(name)
    return [
        f"//{_MANIFESTS[name][0]}:files"
        for name in sorted(reached - direct - {crate})
        if name in FIXTURE_CRATES
    ]


# The crates whose own folder holds fixture files that the tests of the crates
# above them read through the fixtures' test-utils.
FIXTURE_CRATES = {"bae-import-base"}

TEST_DATA = {
    # The wiring tests read every crate's sources and schema files.
    "bae-fragments-build": ["//:schema_inputs"]
    + [f"//{folder}:files" for name, (folder, _) in sorted(_MANIFESTS.items()) if name != "bae-fragments-build"],
} | {name: _fixture_data(name) for name in _MANIFESTS if name != "bae-fragments-build" and _fixture_data(name)}

# The files compiled into the GPUI kit.
MEMBER_COMPILE_DATA = {"bae-gpui-bae-kit": ["//:gpui_theme_assets"]}

# The Rust modules Bazel generates for each crate's library.
MEMBER_LIB_GENERATED_SRCS = {"bae-gpui-bae-kit": [":theme_palette"]}

# The run on a Mac of the tests that compile for a Mac alone, over the test
# program `tests`. A crate that gets its first such test needs a row in EXTRA.
def _mac_only_tests(tests):
    return """
load("//bazel:mac.bzl", "mac_only_test")

mac_only_test(
    name = "mac_only_tests",
    tests = "%s",
)
""" % tests

# Targets of a crate's BUILD file that no manifest names.
EXTRA = {
    "bae-app-base": _mac_only_tests(":test_integration_binary"),
    "bae-import-base": _mac_only_tests(":unit_tests_binary"),
    "bae-playback": _mac_only_tests(":unit_tests"),
    # What bazel/bridge generates the shared crate's bindings with.
    "bae-bridge-editing": 'exports_files(["uniffi.toml"])',
    "bae-bridge-import": 'exports_files(["uniffi.toml"])',
    "bae-bridge-people": 'exports_files(["uniffi.toml"])',
    "bae-bridge-playback": 'exports_files(["uniffi.toml"])',
    "bae-bridge-playlists": 'exports_files(["uniffi.toml"])',
    "bae-bridge-sync": 'exports_files(["uniffi.toml"])',
    "bae-bridge-search": """
exports_files(["uniffi.toml"])
""",
    "bae-bridge-motion": 'exports_files(["uniffi.toml"])',
    "bae-bridge-album-grid": 'exports_files(["uniffi.toml"])',
    "bae-bridge-albums": 'exports_files(["uniffi.toml"])',
    "bae-bridge-settings": 'exports_files(["uniffi.toml"])',
    "bae-bridge-transfers": 'exports_files(["uniffi.toml"])',
    "bae-bridge-shared": """
exports_files(["uniffi.toml"])
""",
    "bae-gpui-bae-kit": r"""
load("//bazel:generated_files.bzl", "generated_files")

generated_files(
    name = "desktop_strings",
    srcs = [
        "//apps/BaeKit/Sources/BaeKit:string_catalog_sources",
        "//apps/bae-macos/bae:string_catalog_sources",
        "//bae-bridge:loc/catalog.toml",
    ],
    outs = ["strings.rs"],
    cmd = "set --; for catalog in $(execpaths //apps/BaeKit/Sources/BaeKit:string_catalog_sources) " +
          "$(execpaths //apps/bae-macos/bae:string_catalog_sources); do " +
          "set -- \"$$@\" --xcstrings \"$$catalog\"; done; " +
          "$(execpath //tools/bae-loc:loc-gen) emit --target rust --out-dir $(@D) " +
          "--catalog $(execpath //bae-bridge:loc/catalog.toml) \"$$@\"",
    tools = ["//tools/bae-loc:loc-gen"],
)

# The GPUI theme, which BaeKit compiles as its theme module.
generated_files(
    name = "theme_palette",
    srcs = [
        "//:design/theme.toml",
        "//:design/system/tokens.json",
    ],
    outs = ["generated/theme.rs"],
    cmd = "$(execpath //tools/bae-theme:theme-gen) emit --target gpui --out-dir $(@D)" +
          " --theme $(execpath //:design/theme.toml) --tokens $(execpath //:design/system/tokens.json)",
    tools = ["//tools/bae-theme:theme-gen"],
)
""",
    "bae-gpui-services": """
filegroup(
    name = "artwork_model_notices",
    srcs = ["artwork/NOTICE.md"],
)
""",
    "bae-gpui-motion": """
load("//bazel:motion_checks.bzl", "motion_recorder_checks")

# The recorder's lints, on Linux (bazel/motion_checks.bzl).
motion_recorder_checks(
    name = "recorder_checks",
    programs = [
        ":bae-gpui-motion",
        ":record-motion",
    ],
    target_compatible_with = ["@platforms//os:linux"],
)

# Runtime libraries beside the program for a Linux measurement bundle.
filegroup(
    name = "bundle",
    srcs = [
        ":record-motion",
        "//bazel/deps:ffmpeg",
        "//bazel/deps:libvips",
    ],
    tags = ["manual"],
    target_compatible_with = select({
        "//bazel/config:gpui_motion_linux": [],
        "//conditions:default": ["@platforms//:incompatible"],
    }),
)
""",
    "bae-gpui": """
# The program on this Mac (apps/bae-gpui/mac), which the person runs by hand.
# `builds-next bazel` reads the `person-app` tag from the target a run names, so the alias
# has it too.
alias(
    name = "run",
    actual = "//apps/bae-gpui/mac:run",
    tags = ["person-app"],
)

# Installs the program as an app on this Mac (apps/bae-gpui/mac).
alias(
    name = "install-local-release",
    actual = "//apps/bae-gpui/mac:install-local-release",
    tags = [
        "manual",
        "person-app",
    ],
)

_CAPTURE_INPUTS = [
    "//apps/bae-gpui/native:CMakeLists.txt",
    "//apps/bae-gpui/native:sentry.c",
    "@sentry_native//:CMakeLists.txt",
    "@sentry_native//:sources",
]

_CAPTURE_ARGS = (
    ' "$(execpath //apps/bae-gpui/native:CMakeLists.txt)" ' +
    '"$(execpath @sentry_native//:CMakeLists.txt)" "$(@D)"'
)

_CMAKE_LINUX = "@gpui_crash_cmake_linux//:bin/cmake"
_LLVM_CLANG = "@@toolchains_llvm++llvm+llvm_linux_x86_64_llvm//:bin/clang"
_CURL_HEADER = "@gpui_crash_curl_headers//:include/curl/curl.h"
_NINJA = "@gpui_crash_ninja_linux//:ninja"

# An x86-64 worker builds the crash reporter for either CPU.
_LINUX_CRASH_SYSROOT = select({
    "//bazel/platforms:is_linux_aarch64": "aarch64 external/+debian_sysroots+linux_aarch64_sysroot",
    "//conditions:default": "x86_64 external/+debian_sysroots+linux_x86_64_sysroot",
})

genrule(
    name = "crash_runtime_linux",
    srcs = _CAPTURE_INPUTS + [
        _CURL_HEADER,
        "@gpui_crash_curl_headers//:headers",
    ] + select({
        "//bazel/platforms:is_linux_aarch64": ["@linux_aarch64_sysroot//:sysroot"],
        "//conditions:default": ["@linux_x86_64_sysroot//:sysroot"],
    }),
    outs = ["libbae_crash_capture.so", "crashpad_handler"],
    cmd = '"$(execpath //apps/bae-gpui/native:build_capture)"' + _CAPTURE_ARGS + " linux " + _LINUX_CRASH_SYSROOT + ' "$(execpath %s)" "$(execpath %s)" "$(execpath %s)" "$(execpath %s)"' % (
        _CMAKE_LINUX,
        _LLVM_CLANG,
        _CURL_HEADER,
        _NINJA,
    ),
    exec_compatible_with = ["@platforms//os:linux", "@platforms//cpu:x86_64"],
    target_compatible_with = ["@platforms//os:linux"],
    tools = [
        "//apps/bae-gpui/native:build_capture",
        _CMAKE_LINUX,
        _LLVM_CLANG,
        _NINJA,
        "@@toolchains_llvm++llvm+llvm_linux_x86_64_llvm//:ranlib",
        "@gpui_crash_cmake_linux//:share",
    ] + select({
        "//bazel/platforms:is_linux_aarch64": ["@llvm_linux_x86_64//:all-files-aarch64-linux"],
        "//conditions:default": ["@llvm_linux_x86_64//:all-files-x86_64-linux"],
    }),
)

_WINDOWS_CRASH_RUNTIME = ["bae_crash_capture.dll", "crashpad_handler.exe"]
_WINDOWS_CRASH_CPU = select({
    "//apps/bae-gpui/native:windows_arm64": "ARM64",
    "//conditions:default": "x64",
})

# vcvarsall selects the target compiler and puts CMake and NMake on PATH.
genrule(
    name = "crash_runtime_windows",
    srcs = _CAPTURE_INPUTS + ["//apps/bae-gpui/native:build_capture.py"],
    outs = _WINDOWS_CRASH_RUNTIME,
    cmd_bat = r'call "%BAZEL_VC%\\Auxiliary\\Build\\vcvarsall.bat" ' + _WINDOWS_CRASH_CPU +
              r' && "%pythonLocation%\\python.exe" "$(execpath //apps/bae-gpui/native:build_capture.py)"' +
              _CAPTURE_ARGS + " windows " + _WINDOWS_CRASH_CPU,
    exec_compatible_with = ["@platforms//os:windows"],
    target_compatible_with = ["@platforms//os:windows"],
)

filegroup(
    name = "crash_runtime",
    srcs = select({
        "//apps/bae-gpui/native:is_windows": [":crash_runtime_windows"],
        "@platforms//os:linux": [":crash_runtime_linux"],
        "//conditions:default": [],
    }),
)

# The program that a release ships, which the release targets
# (//apps/bae-gpui/release) build in the configuration of their edition. bae has
# the crash reporter, and baeium sends no crash reports. The program compiles
# the sources of `bae` with that program's dependencies, and libloading, which
# loads the crash runtime. On Windows it links its icon and version block.
_APP = existing_rule("bae")

_BAEIUM_RELEASES = [
    "//bazel/config:gpui_linux_baeium_release",
    "//bazel/config:windows_baeium",
]

rust_binary(
    name = "bae_release",
    srcs = glob(["src/**/*.rs"]),
    crate_features = select({
        config: ["baeium"]
        for config in _BAEIUM_RELEASES
    } | {"//conditions:default": []}),
    crate_root = "src/main.rs",
    edition = "2021",
    stamp = 1,
    rustc_env = MEMBER_RUSTC_ENV,
    rustc_env_files = ["//apps/bae-gpui/native:release.env"],
    lint_config = ":lints",
    rustc_flags = ["--cfg=bae_release"] + select({
        config: []
        for config in _BAEIUM_RELEASES
    } | {"//conditions:default": ["--cfg=bae_native_crashes"]}) + select({
        # Crash reports match the program to its symbols by the build ID, and
        # the release's folder has the libraries in lib/.
        "@platforms//os:linux": [
            "-Clink-arg=-Wl,--build-id",
            "-Clink-arg=-Wl,-rpath,$$ORIGIN/../lib",
        ],
        "//conditions:default": [],
    }) + MEMBER_RUSTC_FLAGS + GPUI_RUSTC_FLAGS,
    deps = _APP["deps"] + select({
        "//bazel/config:gpui_windows": ["@crates//:libloading-0.8.9"],
        "//conditions:default": ["@crates_bridge//:libloading-0.8.9"],
    }),
    link_deps = select({
        "//bazel/config:windows": ["//apps/bae-gpui/release:bae_windows_resource"],
        "//bazel/config:windows_baeium": ["//apps/bae-gpui/release:baeium_windows_resource"],
        "//conditions:default": [],
    }),
    proc_macro_deps = _APP["proc_macro_deps"],
    aliases = _APP["aliases"],
    tags = ["manual"],
    # A release takes its crates from `crates_bridge`. The Windows compile check
    # (//apps/bae-gpui/windows) compiles the program with those of `crates`.
    target_compatible_with = select({
        "//bazel/config:gpui_linux_baeium_release": [],
        "//bazel/config:gpui_linux_release": [],
        "//bazel/config:gpui_windows": [],
        "//bazel/config:windows": [],
        "//bazel/config:windows_baeium": [],
        "//conditions:default": ["@platforms//:incompatible"],
    }),
)

rust_test(
    name = "native_crash_tests",
    srcs = [
        "src/native_capture.rs",
        "src/native_crash_tests.rs",
        "src/release_diagnostics.rs",
    ],
    crate_root = "src/native_crash_tests.rs",
    edition = "2021",
    lint_config = ":lints",
    data = [":crash_runtime"],
    windows_runtime = _WINDOWS_CRASH_RUNTIME,
    rustc_env = MEMBER_RUSTC_ENV,
    rustc_flags = ["-Cdebuginfo=2"] + select({
        "//bazel/platforms:is_linux_x86_64": ["-Clink-arg=-Wl,--build-id"],
        "//conditions:default": [],
    }) + MEMBER_RUSTC_FLAGS,
    deps = [
        ":bae-gpui",
        "//apps/bae-gpui/bae-kit:bae-gpui-bae-kit",
        "@crates//:flate2-1.1.10",
        "@crates//:libloading-0.8.9",
        "@crates//:object-0.40.0",
        "@crates//:serde_json-1.0.157",
        "@crates//:tempfile-3.27.0",
    ],
    target_compatible_with = select({
        "//bazel/platforms:is_linux_x86_64": [],
        "//apps/bae-gpui/native:is_windows": [],
        "//conditions:default": ["@platforms//:incompatible"],
    }),
)
""",
    "bae-bridge": """
# What bazel/bridge generates the bindings with, what bazel/ios installs the
# iOS bindings with, and the strings catalog that BaeKit's core strings and the
# Android app's come from.
exports_files([
    "bae_bridgeFFI.modulemap",
    "install-swift-bindings.sh",
    "loc/catalog.toml",
    "swift-cancellable.py",
    "swift-cancellable.toml",
    "uniffi.toml",
])
""",
}


def _mac_bridge_crate_configs(gen):
    """The first Mac configuration with each library's compile graph: `dev`,
    which the GPUI app's Mac program takes, or a bridge's."""
    configs = {
        config.name: config
        for config in gen["CONFIGS"]
        if config.name == "dev" or config.name.startswith("macos") and config.name != "macos_opt"
    }
    members = gen["MEMBERS"]
    member_ids = gen["MEMBER_IDS"]
    packages = gen["PACKAGES"]
    dep_label = gen["dep_label"]
    is_proc_macro = gen["is_proc_macro"]
    builds = gen["MEMBER_BUILDS"]
    graphs = {}

    @cache
    def compile_graph(config, name):
        build = builds[config][name]
        dependencies = tuple(
            (
                dep_label(configs[config], package),
                extern,
                compile_graph(config, packages[package]["name"])
                if package in member_ids and not is_proc_macro(package)
                else None,
            )
            for package, extern in sorted(build.deps["normal"])
        )
        shape = (
            tuple(configs[config].cfgs),
            tuple(build.features),
            dependencies,
            tuple(sorted(build.deps["build"])),
        )
        return graphs.setdefault(shape, len(graphs))

    shared_configs = {}
    for name in sorted(members):
        first = {}
        shared = {}
        for config in configs:
            if name in builds[config]:
                representative = first.setdefault(compile_graph(config, name), config)
                if representative != config:
                    shared[config] = representative
        if shared:
            shared_configs[gen["member_label"](name)] = shared
    return shared_configs


def EXTRA_FILES(gen):
    """The .bzl files, besides the generator's own, that bae's rules load."""
    header, members, starlark_list = gen["HEADER"], gen["MEMBERS"], gen["starlark_list"]

    # The bridge's cargo features in each bridge configuration. A configuration
    # of more packages names each feature after its package.
    def bridge_features(selection):
        named = [feature.rpartition("/") for feature in selection[-1].split(",")]
        return ",".join(feature for package, _, feature in named if package in ("", "bae-bridge"))

    features = "".join(
        f'    "{config.name}": "{bridge_features(config.selection)}",\n'
        for config in gen["CONFIGS"]
        if config.selection[:2] == ["-p", "bae-bridge"]
    )

    # The build step of each crate that runs bae-fragments-build's, which its
    # `links` key names.
    steps = sorted(
        json.dumps(f"//{gen['package_dir'](name)}:build_script")
        for name, package in members.items()
        if package.get("links") == name.replace("-", "_") + "_sql"
    )

    # Each member crate's targets' root files, and whether each is a test, a
    # bench or an example.
    targets = []
    for name in sorted(members):
        roots = [
            (
                Path(target["src_path"]).relative_to(gen["ROOT"]).as_posix(),
                any(kind in ("test", "bench", "example") for kind in target["kind"]),
            )
            for target in members[name]["targets"]
        ]
        if name == "bae-gpui":
            roots.append(("apps/bae-gpui/src/native_crash_tests.rs", True))
        entries = "".join(f'        "{path}": {test},\n' for path, test in sorted(roots))
        targets.append(f'    "{gen["package_dir"](name)}": {{\n{entries}    }},\n')

    return {
        "bazel/config/mac_bridge_crate_configs.bzl": header
        + '"""The Mac configurations that share a Rust library and its dependencies."""\n\n'
        + f"MAC_BRIDGE_CRATE_CONFIGS = {json.dumps(_mac_bridge_crate_configs(gen), indent=4)}\n",
        "bazel/config/features.bzl": header
        + '"""The bridge\'s cargo features in each bridge configuration."""\n\n'
        + f"BRIDGE_FEATURES = {{\n{features}}}\n",
        "bazel/fragment_steps.bzl": header
        + '"""The build step of each crate that runs bae-fragments-build\'s, whose\n'
        + 'output folder holds the fragments the crate hands on."""\n\n'
        + f"FRAGMENT_STEPS = {starlark_list(steps, 0)}\n",
        "bazel/rust_targets.bzl": header
        + '"""Each member crate\'s targets: each target\'s root file, and whether\n'
        + 'the target is a test, a bench or an example, code that never ships."""\n\n'
        + "RUST_TARGETS = {\n"
        + "".join(targets)
        + "}\n",
    }
