"""One configuration for the steps that no platform changes.

A step whose command and inputs are the same for each platform, such as one that
reads a crate's Cargo.toml, would run and be cached once for each platform that
a build reaches it from. A rule with this transition makes its steps in one
configuration, whichever platform the target that uses them builds for.
"""

# The options that a build for one platform sets and a build for another does not,
# with their values in a build under --config=box (.bazelrc), so that these
# steps' paths are the ones that its compiles already name. The rules_apple
# transition sets the Apple ones on everything that an Apple app or test bundle
# depends on, and rules_android's sets dynamic_mode on an app's libraries.
PLATFORM_OPTIONS = {
    "//command_line_option:apple_platform_type": "macos",
    "//command_line_option:apple_split_cpu": "",
    "//command_line_option:compiler": None,
    "//command_line_option:cpu": "darwin_arm64",
    "//command_line_option:dynamic_mode": "default",
    "//command_line_option:fission": [],
    "//command_line_option:grte_top": None,
    "//command_line_option:ios_minimum_os": None,
    # The CPUs that a command or a test that builds for an iOS device asks for.
    "//command_line_option:ios_multi_cpus": [],
    "//command_line_option:macos_minimum_os": "15.0",
    "//command_line_option:minimum_os_version": None,
    "//command_line_option:platforms": ["//bazel/platforms:linux_x86_64"],
    "//command_line_option:tvos_minimum_os": None,
    "//command_line_option:watchos_minimum_os": None,
}

# What selects the bridge's features and optimizes bae's crates, which only the
# bridge's Rust reads, and what the GPUI app's Windows check asks of rustc.
_RUST_OPTIONS = {
    "//bazel/config:bridge": "dev_linux",
    "//bazel:optimize_workspace_crates": False,
    "@rules_rust//rust/settings:always_enable_metadata_output_groups": False,
    "@rules_rust//rust/settings:extra_rustc_flags": [],
}

# An app's edition and kind. A rule whose files differ by them, such as the
# bridge's bindings, has the attribute `by_edition`, which keeps them.
_EDITION_OPTIONS = {
    "//bazel:edition": "bae",
    "//bazel:kind": "dev",
}

_COMPILATION_MODE = "//command_line_option:compilation_mode"

# Where crates compile. The checks' lints ask for a Rust toolchain on each target,
# and on a Mac that compiles the crates itself no toolchain builds for Linux.
_RUST_EXEC = "//bazel/rust:rust_exec"
_MAC_COMPILES = {"//command_line_option:platforms": ["@apple_support//platforms:macos_arm64"]}

def _platform_independent_impl(settings, attr):
    by_edition = getattr(attr, "by_edition", False)
    edition = settings if by_edition else _EDITION_OPTIONS

    # A build that the release ships is for one platform. Its bindings are read
    # from the library it ships, so that it compiles no other platform's. bazel-rs
    # gives the compilation mode as a value that equals no string.
    ships = by_edition and settings["//bazel:kind"] == "release" and str(settings[_COMPILATION_MODE]) == "opt"
    compiles = _MAC_COMPILES if settings[_RUST_EXEC] == "macos" else {}
    platform = settings if ships else PLATFORM_OPTIONS | compiles
    return (
        {option: platform[option] for option in PLATFORM_OPTIONS} |
        _RUST_OPTIONS |
        {option: edition[option] for option in _EDITION_OPTIONS}
    )

platform_independent = transition(
    implementation = _platform_independent_impl,
    inputs = PLATFORM_OPTIONS.keys() + _EDITION_OPTIONS.keys() + [_COMPILATION_MODE, _RUST_EXEC],
    outputs = PLATFORM_OPTIONS.keys() + _RUST_OPTIONS.keys() + _EDITION_OPTIONS.keys(),
)
