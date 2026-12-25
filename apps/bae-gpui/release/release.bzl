"""The GPUI app as a release for Linux or Windows ships it.

A release target is a folder with the program of one edition, the libraries it
loads and the notices it carries, built in the release's compiler settings
(bazel/release.bzl) for the platform of the command (`--platforms`). An
installer packs this folder. On Linux an AppImage packs the AppDir that
`gpui_appdir` lays it out in. On Windows the program links the icon and the
version block of `gpui_windows_resource`.
"""

load("@bazel_tools//tools/cpp:toolchain_utils.bzl", "find_cpp_toolchain", "use_cpp_toolchain")
load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("//bazel:release.bzl", "RELEASE_INPUTS", "RELEASE_OUTPUTS", "release_settings")

_BRIDGE = "//bazel/config:bridge"

def _release_transition_impl(settings, attr):
    return release_settings(settings, lto = attr.lto) | {_BRIDGE: attr.config}

_release_transition = transition(
    implementation = _release_transition_impl,
    inputs = RELEASE_INPUTS,
    outputs = RELEASE_OUTPUTS + [_BRIDGE],
)

def _gpui_release_impl(ctx):
    windows = ctx.target_platform_has_constraint(ctx.attr._windows[platform_common.ConstraintValueInfo])
    program = ctx.attr.program[0]
    app = ctx.actions.declare_directory(ctx.label.name)
    symbols = ctx.actions.declare_directory(ctx.label.name + "_symbols")

    args = ctx.actions.args()
    args.add(ctx.file._stage)
    args.add("--checker", ctx.file._checker)
    args.add("--licenses-checker", ctx.file._licenses_checker)
    args.add("--name", ctx.attr.edition)
    args.add("--program", program[DefaultInfo].files_to_run.executable)
    args.add_all("--libraries", ctx.files.libraries, expand_directories = False)
    args.add_all("--beside", ctx.files.crash_runtime)
    args.add_all("--notices", ctx.files.notices)
    args.add("--app", app.path)
    args.add("--symbols", symbols.path)

    tools = []
    inputs = [ctx.file._stage, ctx.file._checker, ctx.file._licenses_checker] + ctx.files._license_check_tables
    if windows:
        pdbs = program[OutputGroupInfo].pdb_file.to_list()
        inputs += pdbs
        args.add("--windows", ctx.attr.cpu)
        args.add_all("--pdb", pdbs)
    else:
        cc_toolchain = find_cpp_toolchain(ctx)
        tools.append(cc_toolchain.all_files)
        args.add("--objcopy", cc_toolchain.objcopy_executable)

    python = ctx.attr._python[platform_common.TemplateVariableInfo].variables["PYTHON3"]
    ctx.actions.run(
        executable = python,
        arguments = [args],
        inputs = depset(
            inputs + ctx.files.program + ctx.files.libraries + ctx.files.crash_runtime + ctx.files.notices,
            transitive = tools + [ctx.attr._python[DefaultInfo].default_runfiles.files],
        ),
        outputs = [app, symbols],
        mnemonic = "GpuiRelease",
        progress_message = "Assembling %{label}",
    )
    return [
        DefaultInfo(files = depset([app])),
        OutputGroupInfo(symbols = depset([symbols])),
    ]

gpui_release = rule(
    doc = """The folder of the app that a release ships for `edition`. The
`symbols` output group has the program's symbols, which the shipped program
lacks.""",
    implementation = _gpui_release_impl,
    attrs = {
        "config": attr.string(
            doc = "The //bazel/config:bridge configuration of the edition on the platform.",
            mandatory = True,
        ),
        "cpu": attr.string(mandatory = True, values = ["aarch64", "x86_64"]),
        "crash_runtime": attr.label(
            doc = "The crash reporter, which the program loads from beside itself.",
            cfg = _release_transition,
        ),
        "edition": attr.string(mandatory = True, values = ["bae", "baeium"]),
        "libraries": attr.label_list(
            doc = "The archives of the shared libraries that the program loads.",
            cfg = _release_transition,
            mandatory = True,
        ),
        "lto": attr.string(
            doc = "The link-time optimization of the Rust code (//bazel:release.bzl).",
            mandatory = True,
            values = ["fat", "thin"],
        ),
        "notices": attr.label_list(
            doc = "The licence notices that each copy of the app carries.",
            allow_files = True,
            cfg = _release_transition,
            mandatory = True,
        ),
        "program": attr.label(
            cfg = _release_transition,
            executable = True,
            mandatory = True,
        ),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
        "_checker": attr.label(
            default = "//scripts:check-bundled-libraries.py",
            allow_single_file = True,
        ),
        "_license_check_tables": attr.label(
            default = "//bazel/deps:license_check_tables",
            allow_files = True,
        ),
        "_licenses_checker": attr.label(
            default = "//scripts:check-bundled-licenses.py",
            allow_single_file = True,
        ),
        "_python": attr.label(
            default = "@rules_python//python:current_py_toolchain",
            cfg = "exec",
        ),
        "_stage": attr.label(
            default = "//apps/bae-gpui/release:stage_release.py",
            allow_single_file = True,
        ),
        "_windows": attr.label(default = "@platforms//os:windows"),
    },
    toolchains = use_cpp_toolchain(),
)

def _gpui_appdir_impl(ctx):
    appdir = ctx.actions.declare_directory(ctx.label.name)

    args = ctx.actions.args()
    args.add(ctx.file._stage)
    args.add("--release", ctx.file.release.path)
    args.add_all("--icons", ctx.files.icons)
    args.add("--name", ctx.attr.edition)
    args.add("--app-id", ctx.attr.app_id)
    args.add("--appdir", appdir.path)

    python = ctx.attr._python[platform_common.TemplateVariableInfo].variables["PYTHON3"]
    ctx.actions.run(
        executable = python,
        arguments = [args],
        inputs = depset(
            [ctx.file._stage, ctx.file._release_stage, ctx.file.release] + ctx.files.icons,
            transitive = [ctx.attr._python[DefaultInfo].default_runfiles.files],
        ),
        outputs = [appdir],
        mnemonic = "GpuiAppDir",
        progress_message = "Laying out %{label}",
    )
    return [DefaultInfo(files = depset([appdir]))]

gpui_appdir = rule(
    doc = """The AppDir of `edition` on Linux, from its release folder. The
target's name ends in `.AppDir`, which makes vpk keep the folder's layout.""",
    implementation = _gpui_appdir_impl,
    attrs = {
        "app_id": attr.string(
            doc = "The app's ID, Edition::app_id of src/instance.rs, which names its desktop entry and icons.",
            mandatory = True,
        ),
        "edition": attr.string(mandatory = True, values = ["bae", "baeium"]),
        "icons": attr.label_list(
            doc = "The app's icons, each a PNG named by its size.",
            allow_files = [".png"],
            mandatory = True,
        ),
        "release": attr.label(
            doc = "The edition's gpui_release folder.",
            allow_single_file = True,
            mandatory = True,
        ),
        "_python": attr.label(
            default = "@rules_python//python:current_py_toolchain",
            cfg = "exec",
        ),
        "_release_stage": attr.label(
            default = "//apps/bae-gpui/release:stage_release.py",
            allow_single_file = True,
        ),
        "_stage": attr.label(
            default = "//apps/bae-gpui/release:stage_appdir.py",
            allow_single_file = True,
        ),
    },
)

def _gpui_windows_resource_impl(ctx):
    resource = ctx.actions.declare_file(ctx.label.name + ".res")

    args = ctx.actions.args()
    args.add(ctx.file._compile)
    args.add("--rc", ctx.file._rc)
    args.add("--edition", ctx.attr.edition)
    args.add("--icon", ctx.file.icon)
    args.add("--status", ctx.info_file)
    args.add("--out", resource)

    python = ctx.attr._python[platform_common.TemplateVariableInfo].variables["PYTHON3"]
    ctx.actions.run(
        executable = python,
        arguments = [args],
        inputs = depset(
            [ctx.file._compile, ctx.file._rc, ctx.file._rcdll, ctx.file.icon, ctx.info_file],
            transitive = [ctx.attr._python[DefaultInfo].default_runfiles.files],
        ),
        outputs = [resource],
        mnemonic = "GpuiWindowsResource",
        progress_message = "Compiling %{label}",
    )

    # A linker input of the program that depends on this target.
    linker_input = cc_common.create_linker_input(
        owner = ctx.label,
        user_link_flags = depset([resource.path]),
        additional_inputs = depset([resource]),
    )
    return [
        DefaultInfo(files = depset([resource])),
        CcInfo(linking_context = cc_common.create_linking_context(linker_inputs = depset([linker_input]))),
    ]

gpui_windows_resource = rule(
    doc = """The icon and the version block that the Windows program of `edition`
links.""",
    implementation = _gpui_windows_resource_impl,
    attrs = {
        "edition": attr.string(mandatory = True, values = ["bae", "baeium"]),
        "icon": attr.label(mandatory = True, allow_single_file = [".ico"]),
        "_compile": attr.label(
            default = "//apps/bae-gpui/release:compile_windows_resource.py",
            allow_single_file = True,
        ),
        "_python": attr.label(
            default = "@rules_python//python:current_py_toolchain",
            cfg = "exec",
        ),
        "_rc": attr.label(default = "@windows_tools//:rc.exe", cfg = "exec", allow_single_file = True),
        "_rcdll": attr.label(default = "@windows_tools//:rcdll.dll", cfg = "exec", allow_single_file = True),
    },
)
