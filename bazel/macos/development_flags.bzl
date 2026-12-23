"""The flags that bazelrc gives every build for development, which a transition
of an optimized app takes out of its graph.

Each function takes a transition's settings and gives the ones it changes. It
fails when bazelrc no longer holds the flags it names, so that an optimized app
never keeps one unnoticed.
"""

EXTRA_RUSTC_FLAG = "@rules_rust//rust/settings:extra_rustc_flag"
EXTRA_RUSTC_ENV = "@rules_rust//rust/settings:extra_rustc_env"
COPT = "//command_line_option:copt"
SWIFT_COPT = "@rules_swift//swift:copt"

def _without(settings, setting, flags):
    values = settings[setting]
    for start in range(len(values) - len(flags) + 1):
        if values[start:start + len(flags)] == flags:
            return values[:start] + values[start + len(flags):]
    fail("%s is %s, without the development flags %s of bazelrc" % (setting, values, flags))

def without_legacy_symbols(settings):
    """Rust symbol names in rustc's default format (bazel/shared.bazelrc)."""
    return {
        EXTRA_RUSTC_FLAG: _without(settings, EXTRA_RUSTC_FLAG, [
            "-Zunstable-options",
            "-Csymbol-mangling-version=legacy",
        ]),
        EXTRA_RUSTC_ENV: _without(settings, EXTRA_RUSTC_ENV, ["RUSTC_BOOTSTRAP=1"]),
    }

def with_native_debug_info(settings):
    """The debug info of C and Swift that the compilation mode and dSYMs ask for
    (bazel/shared.bazelrc and bazel/swift.bazelrc)."""
    return {
        COPT: _without(settings, COPT, ["-g0"]),
        SWIFT_COPT: _without(settings, SWIFT_COPT, ["-gnone"]),
    }
