"""One configuration for each platform's Rust toolchain.

//bazel/config:bridge selects the features of bae's crates. A Rust toolchain
builds small libraries of its own, such as the one that gives a C program Rust's
allocator, and no feature changes them. The rules with this transition
(bazel/patches/rules_rust-one-toolchain-for-each-platform.patch) build them once
for each platform, whichever bridge the crates that use them build for.
"""

# The third-party crates' value (bazel/patches/rules_rust-bridge-crate-configs.patch),
# and the metadata setting's default, which the GPUI app's Windows check changes for
# its own crates.
_VALUES = {
    "//bazel/config:bridge": "dev",
    "//bazel:optimize_workspace_crates": False,
    "@rules_rust//rust/settings:always_enable_metadata_output_groups": False,
}

def _bridge_independent_impl(_settings, _attr):
    return _VALUES

bridge_independent = transition(
    implementation = _bridge_independent_impl,
    inputs = [],
    outputs = _VALUES.keys(),
)
