"""The native libraries that a Rust library links, which the build scripts of
its crates name, as a C library that an app links and the
folder of dylibs that the app carries in Contents/Frameworks."""

load("@rules_cc//cc/common:cc_common.bzl", "cc_common")
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("@rules_rust//rust:rust_common.bzl", "BuildInfo")

_BuildScriptsInfo = provider(
    doc = "What the build scripts of a crate and its dependencies tell the linker.",
    fields = {
        "dylibs": "depset[File]: the dylibs of the build scripts' data, or the folders that contain them",
        "linkflags": "depset[File]: the build scripts' -l flags",
        "out_dirs": "depset[File]: the build scripts' output folders",
        "searchpaths": "depset[File]: the build scripts' -L flags",
    },
)

def _build_scripts_aspect_impl(target, ctx):
    direct = struct(dylibs = [], linkflags = [], out_dirs = [], searchpaths = [])
    if BuildInfo in target:
        info = target[BuildInfo]
        if info.linker_flags:
            direct.linkflags.append(info.linker_flags)
        if info.link_search_paths:
            direct.searchpaths.append(info.link_search_paths)
        if info.out_dir:
            direct.out_dirs.append(info.out_dir)

        # A released archive gives its dylibs, and one built from source
        # (//bazel/deps:libvips_macos_x86_64) its whole folder.
        direct.dylibs.extend([
            f
            for f in getattr(ctx.rule.files, "data", [])
            if f.extension == "dylib" or f.is_directory
        ])
    # A library's deps, and the library that a bridge_library builds in its
    # own configuration (a list, after its transition).
    library = getattr(ctx.rule.attr, "library", None)
    children = getattr(ctx.rule.attr, "deps", []) + (library if type(library) == "list" else [library] if library else [])
    deps = [d[_BuildScriptsInfo] for d in children if _BuildScriptsInfo in d]
    return [_BuildScriptsInfo(**{
        field: depset(getattr(direct, field), transitive = [getattr(d, field) for d in deps])
        for field in ["dylibs", "linkflags", "out_dirs", "searchpaths"]
    })]

_build_scripts_aspect = aspect(
    implementation = _build_scripts_aspect_impl,
    attr_aspects = ["deps", "library"],
)

def _native_libraries_impl(ctx):
    scripts = ctx.attr.library[_BuildScriptsInfo]
    params = ctx.actions.declare_file(ctx.label.name + ".linkparams")
    frameworks = ctx.actions.declare_directory(ctx.label.name)
    search_inputs = depset(transitive = [scripts.dylibs, scripts.out_dirs])

    args = ctx.actions.args()
    args.add_all("--linkflags", scripts.linkflags)
    args.add_all("--searchpaths", scripts.searchpaths)
    args.add("--params", params)
    args.add("--frameworks", frameworks.path)
    ctx.actions.run(
        executable = ctx.executable._tool,
        arguments = [args],
        inputs = depset(transitive = [scripts.linkflags, scripts.searchpaths, search_inputs]),
        outputs = [params, frameworks],
        mnemonic = "NativeLibraries",
        progress_message = "Finding the native libraries %{label} links",
    )

    linker_input = cc_common.create_linker_input(
        owner = ctx.label,
        user_link_flags = depset([
            "@" + params.path,
            "-Wl,-rpath,@executable_path/../Frameworks",
        ]),
        # The params file names each dylib by its copy in the frameworks
        # folder, so the link reads no build script's output folder.
        additional_inputs = depset([params, frameworks]),
    )
    return [
        DefaultInfo(files = depset([frameworks])),
        CcInfo(linking_context = cc_common.create_linking_context(
            linker_inputs = depset([linker_input]),
        )),
    ]

native_libraries = rule(
    doc = """The libraries that a Rust library's crates link and do not contain.

As a C library, it links them into a binary: each dylib by its path, with the
binary's runpath of Contents/Frameworks, and each system library and framework
by name. Its file is the folder of those dylibs and the @rpath dylibs they
load, each under its install name, for an app's Contents/Frameworks.""",
    implementation = _native_libraries_impl,
    attrs = {
        "library": attr.label(
            doc = "The Rust library, whose crates' build scripts name what it links.",
            aspects = [_build_scripts_aspect],
            mandatory = True,
        ),
        "_tool": attr.label(
            default = "//bazel/macos:native_libraries_tool",
            executable = True,
            cfg = "exec",
        ),
    },
)
