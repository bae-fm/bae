"""What every compile of a workspace crate adds (build_gen_config.py's
MEMBER_RUSTC).

The typed lints, which `--config=check` runs, read the bodies of the
workspace's earlier crates from their metadata. So in a build that is not
optimized, each crate writes every function's MIR there, as unoptimized as the
lints' own compiles leave it. Checks, tests and app builds all compile with
these flags, so they share their cache entries. An optimized build (`-c opt`),
as the build tools' are, adds none of them. A local release's bridge optimizes
these crates in a development build (//bazel:optimize_workspace_crates), and
keeps the debug assertions of one, which rustc turns off with optimization
unless told otherwise: the bridge's test hooks compile with them alone.

RUSTC_BOOTSTRAP opens those unstable options to the stable toolchain. Every
compile gets it, optimized or not: cargo_build_script copies a script's
environment with dict(), which reads no select."""

load("@bazel_skylib//lib:selects.bzl", "selects")

MEMBER_RUSTC_FLAGS = select({
    "//bazel:optimized": [],
    "//bazel:workspace_crates_optimized": [
        "-Copt-level=3",
        "-Cdebug-assertions=on",
    ],
    "//conditions:default": [
        "-Zalways-encode-mir",
        "-Zmir-opt-level=0",
        "-Zmir-enable-passes=-CheckNull,-CheckAlignment",
    ],
})

MEMBER_RUSTC_ENV = {"RUSTC_BOOTSTRAP": "1"}

# The GPUI app's programs for Windows load Media Foundation as the scanner first
# calls it, not as they start, so bae opens on Windows' N editions, which lack it
# (apps/bae-gpui/services/src/scanner_camera/windows.rs).
GPUI_RUSTC_FLAGS = select({
    "@platforms//os:windows": [
        "-Clink-arg=/DELAYLOAD:mf.dll",
        "-Clink-arg=/DELAYLOAD:mfplat.dll",
        "-Clink-arg=/DELAYLOAD:mfreadwrite.dll",
        "-Clink-arg=delayimp.lib",
    ],
    "//conditions:default": [],
})

# The linker can discard unused sections even when the objects reuse section
# names.
BRIDGE_RUSTC_FLAGS = selects.with_or({
    ("//bazel/rust:debug_android", "//bazel/rust:debug_linux"): ["-Zno-unique-section-names"],
    "//conditions:default": [],
})
