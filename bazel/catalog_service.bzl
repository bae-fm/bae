"""What the releases of bae's services ship (service/release.py and
service/release_storage.py).

Each program is optimized and stripped, as each of bae's releases is
(release.bzl). No crash reporter reads their symbols, so they keep no line
tables. Each Worker's WebAssembly module is a crate built for the Worker. The
catalog service's update job is built for the Linux container that runs it, and
the container's image has the files of the Debian sysroot that the job loads.
"""

_LTO = "@rules_rust//rust/settings:lto"
_CODEGEN_UNITS = "@rules_rust//rust/settings:codegen_units"
_EXTRA_RUSTC_FLAG = "@rules_rust//rust/settings:extra_rustc_flag"
_PER_CRATE_FLAGS = "@rules_rust//rust/settings:per_crate_rustc_flag"

_RELEASE_OUTPUTS = [
    "//command_line_option:platforms",
    "//bazel/config:bridge",
    "//command_line_option:compilation_mode",
    _LTO,
    _CODEGEN_UNITS,
    _EXTRA_RUSTC_FLAG,
    _PER_CRATE_FLAGS,
]

def _release_settings(platform, bridge):
    return {
        "//command_line_option:platforms": [str(platform)],
        "//bazel/config:bridge": bridge,
        "//command_line_option:compilation_mode": "opt",
        _LTO: "fat",
        _CODEGEN_UNITS: 1,
        # rules_rust strips debug info alone from `opt`.
        _EXTRA_RUSTC_FLAG: ["-Cstrip=symbols"],
        # Development turns debug assertions on in the third-party crates.
        _PER_CRATE_FLAGS: [],
    }

def _worker_transition_impl(_settings, _attr):
    return _release_settings(Label("//bazel/platforms:wasm32"), "worker")

_worker_transition = transition(
    implementation = _worker_transition_impl,
    inputs = [],
    outputs = _RELEASE_OUTPUTS,
)

def _container_transition_impl(_settings, _attr):
    return _release_settings(Label("//bazel/platforms:linux_x86_64"), "dev_linux")

_container_transition = transition(
    implementation = _container_transition_impl,
    inputs = [],
    outputs = _RELEASE_OUTPUTS,
)

def _worker_module_impl(ctx):
    modules = [file for file in ctx.files.library if file.extension == "wasm"]
    if len(modules) != 1:
        fail("the library builds no one .wasm file: %s" % ctx.files.library)

    module = ctx.actions.declare_file(ctx.attr.out)
    ctx.actions.symlink(output = module, target_file = modules[0])
    return DefaultInfo(files = depset([module]))

worker_module = rule(
    implementation = _worker_module_impl,
    attrs = {
        "library": attr.label(cfg = _worker_transition, mandatory = True),
        "out": attr.string(
            doc = "The module's file name, which the Worker's JavaScript imports.",
            mandatory = True,
        ),
    },
)

def _container_program_impl(ctx):
    program = ctx.executable.program
    out = ctx.actions.declare_file(ctx.label.name + "/" + program.basename)
    ctx.actions.symlink(output = out, target_file = program, is_executable = True)
    return [DefaultInfo(files = depset([out]))]

container_program = rule(
    doc = "The program `program` built for a container of Cloudflare's: this target's one file.",
    implementation = _container_program_impl,
    attrs = {
        "program": attr.label(cfg = _container_transition, executable = True, mandatory = True),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)

def _sysroot_libraries_impl(ctx):
    found = {
        file.basename: file
        for file in ctx.files.sysroot
        if file.dirname.endswith("/usr/lib/x86_64-linux-gnu") and file.basename in ctx.attr.libraries
    }
    missing = [name for name in ctx.attr.libraries if name not in found]
    if missing:
        fail("the sysroot has no %s" % ", ".join(missing))
    return DefaultInfo(files = depset(found.values()))

sysroot_libraries = rule(
    doc = "The libraries of a Debian sysroot for x86-64 with the names `libraries`.",
    implementation = _sysroot_libraries_impl,
    attrs = {
        "libraries": attr.string_list(mandatory = True),
        "sysroot": attr.label(mandatory = True),
    },
)
