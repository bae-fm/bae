"""What every compile of a workspace crate adds in a build that is not optimized
(build_gen_config.py's MEMBER_RUSTC).

The typed lints, which `--config=check` runs, read the bodies of the
workspace's earlier crates from their metadata. So each crate writes every
function's MIR there, as unoptimized as the lints' own compiles leave it, and
RUSTC_BOOTSTRAP opens that unstable option to the stable toolchain. Checks,
tests and app builds all compile with these, so they share their cache entries.
An optimized build (`-c opt`), as the build tools' are, adds nothing."""

load("@bazel_skylib//lib:selects.bzl", "selects")

MEMBER_RUSTC_FLAGS = select({
    "//bazel:optimized": [],
    "//conditions:default": [
        "-Zalways-encode-mir",
        "-Zmir-opt-level=0",
        "-Zmir-enable-passes=-CheckNull,-CheckAlignment",
    ],
})

MEMBER_RUSTC_ENV = select({
    "//bazel:optimized": {},
    "//conditions:default": {"RUSTC_BOOTSTRAP": "1"},
})

# The bridge instantiates Tokio's generic task code for each async operation.
# The legacy format hashes generic arguments in symbol names and keeps function
# names and line tables for backtraces.
BRIDGE_RUSTC_FLAGS = select({
    "//bazel:optimized": [],
    "//conditions:default": [
        "-Zunstable-options",
        "-Csymbol-mangling-version=legacy",
    ],
}) + selects.with_or({
    # Rust's ELF backtraces read zlib-compressed line tables. The linker can
    # discard unused sections even when the objects reuse section names.
    ("//bazel/rust:debug_android", "//bazel/rust:debug_linux"): [
        "-Zdebuginfo-compression=zlib",
        "-Zno-unique-section-names",
    ],
    "//conditions:default": [],
})
