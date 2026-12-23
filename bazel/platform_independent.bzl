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

# What selects the bridge's features and the Mac app's edition, which only bae's
# own code reads, and what the GPUI app's Windows check asks of rustc.
_VARIANT_OPTIONS = {
    "//bazel/config:bridge": "dev_linux",
    "//bazel/macos:edition": "bae",
    "//bazel/macos:kind": "dev",
    "@rules_rust//rust/settings:always_enable_metadata_output_groups": False,
}

_VALUES = PLATFORM_OPTIONS | _VARIANT_OPTIONS

def _platform_independent_impl(_settings, _attr):
    return _VALUES

platform_independent = transition(
    implementation = _platform_independent_impl,
    inputs = [],
    outputs = _VALUES.keys(),
)
