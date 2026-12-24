"""The licenses folder of an app: the licence texts of the libraries that the
app of the target platform bundles, and the list of those libraries.

The folder is `bundled/licenses` in the target's package. The texts come from
the source archives that the builds pin (dists.bzl), so a new version of a
library brings its own text, and the build fails when an archive lacks a file
that bundled_libraries.bzl names.
"""

load(":bundled_libraries.bzl", "OVERVIEW", "libraries_of", "text_name")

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

bundled_licenses = rule(
    implementation = _bundled_licenses_impl,
    attrs = {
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
        "_writer": attr.label(
            default = "//bazel/deps:write_bundled_licenses.py",
            allow_single_file = True,
        ),
        "_android": attr.label(default = "@platforms//os:android"),
        "_ios": attr.label(default = "@platforms//os:ios"),
        "_linux": attr.label(default = "@platforms//os:linux"),
        "_macos": attr.label(default = "@platforms//os:macos"),
        "_windows": attr.label(default = "@platforms//os:windows"),
    },
)
