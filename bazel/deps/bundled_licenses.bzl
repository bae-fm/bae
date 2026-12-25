"""What each release has for the libraries that the app of the target platform
bundles: the licenses folder in the app, with their licence texts and the list
of them, and the archive of the source of those under the LGPL. On Linux the
archive also has the source of libfuse, which the AppImage runtime contains
(packaging_parts.bzl).

The folder is `bundled/licenses` in the target's package. The texts and the
sources come from the archives that the builds pin (dists.bzl), so a new version
of a library brings its own text, and the build fails when an archive lacks a
file that bundled_libraries.bzl names.
"""

load(":bundled_libraries.bzl", "BAE_FFMPEG_SCRIPTS", "OVERVIEW", "libraries_of", "text_name")
load(":packaging_parts.bzl", "APPIMAGE_SOURCES")

def _platform(ctx):
    for platform, constraint in [
        ("android", ctx.attr._android),
        ("ios", ctx.attr._ios),
        ("linux", ctx.attr._linux),
        ("macos", ctx.attr._macos),
        ("windows", ctx.attr._windows),
    ]:
        if ctx.target_platform_has_constraint(constraint[platform_common.ConstraintValueInfo]):
            return platform
    fail("bae ships no app for the platform of %s" % ctx.label)

def _bundled_licenses_impl(ctx):
    libraries = [dict(library, text = text_name(library)) for library in libraries_of(_platform(ctx))]
    names = [library["text"] for library in libraries] + [OVERVIEW]
    outputs = [ctx.actions.declare_file("bundled/licenses/" + name) for name in names]

    manifest = ctx.actions.declare_file(ctx.label.name + "_manifest.json")
    ctx.actions.write(manifest, json.encode({"libraries": libraries, "overview": OVERVIEW}))

    args = ctx.actions.args()
    args.add(ctx.file._writer)
    args.add("--manifest", manifest)
    args.add("--out", outputs[-1].dirname)
    args.add_all("--downloads", ctx.files._downloads)

    python = ctx.attr._python[platform_common.TemplateVariableInfo].variables["PYTHON3"]
    ctx.actions.run(
        executable = python,
        arguments = [args],
        inputs = depset(
            [ctx.file._writer, manifest] + ctx.files._downloads,
            transitive = [ctx.attr._python[DefaultInfo].default_runfiles.files],
        ),
        outputs = outputs,
        mnemonic = "BundledLicenses",
        progress_message = "Writing the licence texts of %{label}",
    )
    return [DefaultInfo(files = depset(outputs))]

_ATTRS = {
    "_downloads": attr.label_list(
        default = [
            "@android_dist_sources//:ffmpeg",
            "@android_dist_sources//:ffmpeg_libraries",
            "@android_dist_sources//:libvips",
        ],
        allow_files = True,
    ),
    "_python": attr.label(
        default = "@rules_python//python:current_py_toolchain",
        cfg = "exec",
    ),
    "_android": attr.label(default = "@platforms//os:android"),
    "_ios": attr.label(default = "@platforms//os:ios"),
    "_linux": attr.label(default = "@platforms//os:linux"),
    "_macos": attr.label(default = "@platforms//os:macos"),
    "_windows": attr.label(default = "@platforms//os:windows"),
}

bundled_licenses = rule(
    implementation = _bundled_licenses_impl,
    attrs = _ATTRS | {
        "_writer": attr.label(
            default = "//bazel/deps:write_bundled_licenses.py",
            allow_single_file = True,
        ),
    },
)

def _bundled_library_sources_impl(ctx):
    platform = _platform(ctx)
    libraries = libraries_of(platform)
    downloads = {file.basename: file for file in ctx.files._downloads + ctx.files._appimage_sources}

    names = [BAE_FFMPEG_SCRIPTS]
    for library in libraries:
        if "LGPL" in library["licence"]:
            names.append(library["archive"])
            if "patch" in library:
                names.append(library["patch"])
    if platform == "linux":
        names += APPIMAGE_SOURCES.keys()
    missing = [name for name in names if name not in downloads]
    if missing:
        fail("%s are not downloads of the build" % ", ".join(missing))
    files = [(name, downloads[name]) for name in names]

    # The scripts that build libvips, under their paths in the repository.
    if "libvips" in [library["name"] for library in libraries]:
        files += [(script.short_path, script) for script in ctx.files._libvips_scripts]

    name = "bae-%s-library-sources" % platform
    archive = ctx.actions.declare_file(name + ".tar")
    manifest = ctx.actions.declare_file(ctx.label.name + "_manifest.json")
    ctx.actions.write(manifest, json.encode([[name + "/" + path, file.path] for path, file in files]))

    args = ctx.actions.args()
    args.add(ctx.file._writer)
    args.add("--manifest", manifest)
    args.add("--out", archive)

    python = ctx.attr._python[platform_common.TemplateVariableInfo].variables["PYTHON3"]
    ctx.actions.run(
        executable = python,
        arguments = [args],
        inputs = depset(
            [ctx.file._writer, manifest] + [file for _, file in files],
            transitive = [ctx.attr._python[DefaultInfo].default_runfiles.files],
        ),
        outputs = [archive],
        mnemonic = "BundledLibrarySources",
        progress_message = "Archiving the libraries' source of %{label}",
    )
    return [DefaultInfo(files = depset([archive]))]

bundled_library_sources = rule(
    implementation = _bundled_library_sources_impl,
    attrs = _ATTRS | {
        "_appimage_sources": attr.label(
            default = "@android_dist_sources//:appimage",
            allow_files = True,
        ),
        "_libvips_scripts": attr.label(
            default = "//scripts:libvips_source_scripts",
            allow_files = True,
        ),
        "_writer": attr.label(
            default = "//bazel/deps:write_library_sources.py",
            allow_single_file = True,
        ),
    },
)
