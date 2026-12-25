"""The compiler settings of every app that bae releases, on each platform.

Each platform's release rule sets them on the whole graph of a release target
with a transition (bazel/macos, bazel/ios and bazel/android's release.bzl, and
apps/bae-gpui/release), so that a build of the target takes no flag and a
development build keeps its own.

Each setting, and why the release has it:

- `--compilation_mode=opt`: rustc's opt-level 3, clang's -O2, Swift's -O with
  whole-module optimization, and no debug assertions in bae's own crates.
- Fat LTO: rustc merges the Rust graph into one unit and optimizes it as a
  whole, which inlines across crates and drops the code that no exported
  function reaches. The Rust code is most of each app. The merged graph needs
  more memory than GitHub's runners have, so the Android and Windows jobs add
  swap (.github/actions/add-swap), and macOS adds its own.
- Thin LTO for the Mac and Linux apps: rustc optimizes each crate apart and
  inlines across them from summaries. With fat LTO, GitHub's Mac runner took more
  than five hours to build bae, and it stopped baeium at its limit of six hours
  for a job. On Linux, fat LTO of baeium took 14 GB of the runner's 16 GB and
  23 GB of swap for more than an hour, and GitHub lost runners that ran it. Thin
  LTO takes 14 GB and 4 GB of swap for 15 minutes, so the Linux job adds swap
  too.
- One codegen unit: rustc splits no crate into parts that it optimizes apart.
- No debug assertions in the third-party crates, which development turns on.
- Line tables, and the debug info that clang and Swift write in this mode. The
  crash reporter names a crash's functions, files and lines by them. Each
  platform's packaging moves them to a file of their own and ships the program
  without them.
- rustc's own symbol names: development's legacy names need an unstable flag,
  and a release compiles with the stable compiler alone.

Unwinding stays on: the bridge turns a panic into an error that the app shows,
which `panic=abort` would turn into a crash.
"""

load(
    "//bazel/macos:development_flags.bzl",
    "COPT",
    "EXTRA_RUSTC_ENV",
    "EXTRA_RUSTC_FLAG",
    "SWIFT_COPT",
    "with_native_debug_info",
    "without_legacy_symbols",
)

# What a release target's transition sets beside the compiler settings.
EDITION = "//bazel:edition"
KIND = "//bazel:kind"

# The link of the Mac and iPhone releases' program, which no plug-in loads into:
# it exports no symbol. The table of 32,000 names was 5 MB of the iPhone's
# program, and `strip -x` keeps each exported name.
APPLE_LINKOPTS = ["-no_exported_symbols"]

_LTO = "@rules_rust//rust/settings:lto"
_CODEGEN_UNITS = "@rules_rust//rust/settings:codegen_units"
_PER_CRATE_FLAGS = "@rules_rust//rust/settings:per_crate_rustc_flag"

# The per-crate flag of a development build that turns debug assertions on in
# the third-party crates.
_DEBUG_ASSERTIONS = "@-Cdebug-assertions=on"

RELEASE_INPUTS = [COPT, EXTRA_RUSTC_ENV, EXTRA_RUSTC_FLAG, SWIFT_COPT, _PER_CRATE_FLAGS]

RELEASE_OUTPUTS = RELEASE_INPUTS + [
    "//command_line_option:apple_generate_dsym",
    "//command_line_option:compilation_mode",
    _CODEGEN_UNITS,
    _LTO,
]

def release_settings(settings, lto = "fat"):
    """The release's compiler settings, from a development build's.

    Args:
        settings: a transition's settings, which hold RELEASE_INPUTS.
        lto: the link-time optimization of the Rust code, `fat` or `thin`.

    Returns:
        A dict of RELEASE_OUTPUTS.
    """
    changed = without_legacy_symbols(settings) | with_native_debug_info(settings)

    # A later flag wins over development's -Cdebuginfo=0 and over
    # rules_rust's -Cstrip=debuginfo for `opt`.
    changed[EXTRA_RUSTC_FLAG] = changed[EXTRA_RUSTC_FLAG] + [
        "-Cdebuginfo=line-tables-only",
        "-Cstrip=none",
    ]
    return changed | {
        "//command_line_option:apple_generate_dsym": True,
        "//command_line_option:compilation_mode": "opt",
        _CODEGEN_UNITS: 1,
        _LTO: lto,
        _PER_CRATE_FLAGS: [
            flag
            for flag in settings[_PER_CRATE_FLAGS]
            if not flag.endswith(_DEBUG_ASSERTIONS)
        ],
    }
