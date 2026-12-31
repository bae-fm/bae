"""What the releases of bae's two Workers ship: the catalog service
(service/release.py) and the relay (service/relay.py).

A Worker's WebAssembly module is its crate built for the Worker. The one that a
release ships is optimized and stripped, as each of bae's releases is
(release.bzl). No crash reporter reads its symbols, so it keeps no line tables.
The one that a test runs has the build's own settings, since `--config=lints`
refuses an optimized target that CI's `//...` reaches (no_optimized.bzl).

The catalog service's update job is installed on a Mac, optimized as a local release of an app is
(bazel/macos/local_release.bzl).
"""

load("//bazel/bridge:defs.bzl", "MAC_PROGRAM_INPUTS", "MAC_PROGRAM_OUTPUTS", "mac_program_settings")

load(
    "//bazel/macos:local_release.bzl",
    "LOCAL_RELEASE_INPUTS",
    "LOCAL_RELEASE_OUTPUTS",
    "local_release_settings",
)

_LTO = "@rules_rust//rust/settings:lto"
_CODEGEN_UNITS = "@rules_rust//rust/settings:codegen_units"
_EXTRA_RUSTC_FLAG = "@rules_rust//rust/settings:extra_rustc_flag"
_PER_CRATE_FLAGS = "@rules_rust//rust/settings:per_crate_rustc_flag"

_OPTIMIZED = [
    "//command_line_option:compilation_mode",
    _LTO,
    _CODEGEN_UNITS,
    _EXTRA_RUSTC_FLAG,
    _PER_CRATE_FLAGS,
]

def _worker_transition_impl(settings, attr):
    worker = {
        "//command_line_option:platforms": [str(Label("//bazel/platforms:wasm32"))],
        "//bazel/config:bridge": "worker",
    }
    if not attr.optimized:
        return {output: settings[output] for output in _OPTIMIZED} | worker
    return worker | {
        "//command_line_option:compilation_mode": "opt",
        _LTO: "fat",
        _CODEGEN_UNITS: 1,
        # rules_rust strips debug info alone from `opt`.
        _EXTRA_RUSTC_FLAG: ["-Cstrip=symbols"],
        # Development turns debug assertions on in the third-party crates.
        _PER_CRATE_FLAGS: [],
    }

_worker_transition = transition(
    implementation = _worker_transition_impl,
    inputs = _OPTIMIZED,
    outputs = [
        "//command_line_option:platforms",
        "//bazel/config:bridge",
    ] + _OPTIMIZED,
)

def _worker_module_impl(ctx):
    modules = [file for file in ctx.files.library if file.extension == "wasm"]
    if len(modules) != 1:
        fail("the library builds no one .wasm file: %s" % ctx.files.library)

    # The name the Worker's JavaScript imports, in a folder of this target's own,
    # since a package can build one module both optimized and not.
    module = ctx.actions.declare_file(ctx.label.name + "/" + ctx.attr.module)
    ctx.actions.symlink(output = module, target_file = modules[0])
    return DefaultInfo(files = depset([module]))

worker_module = rule(
    implementation = _worker_module_impl,
    attrs = {
        "library": attr.label(cfg = _worker_transition, mandatory = True),
        "module": attr.string(mandatory = True),
        "optimized": attr.bool(default = True),
    },
)

def _local_program_transition_impl(settings, _attr):
    return mac_program_settings(settings, "dev") | local_release_settings(settings)

_local_program_transition = transition(
    implementation = _local_program_transition_impl,
    inputs = MAC_PROGRAM_INPUTS + LOCAL_RELEASE_INPUTS,
    outputs = MAC_PROGRAM_OUTPUTS + LOCAL_RELEASE_OUTPUTS,
)

def _local_program_impl(ctx):
    program = ctx.executable.program
    out = ctx.actions.declare_file(ctx.label.name + "/" + program.basename)
    ctx.actions.symlink(output = out, target_file = program, is_executable = True)
    return [DefaultInfo(files = depset([out]))]

local_program = rule(
    doc = "The program `program` built as a local release: this target's one file.",
    implementation = _local_program_impl,
    attrs = {
        "program": attr.label(cfg = _local_program_transition, executable = True, mandatory = True),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
