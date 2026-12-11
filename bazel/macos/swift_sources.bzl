"""The Swift files of a module and of the modules it imports, under one
folder: each folder of the Mac app is a package of its own, so no glob of
another package reaches them."""

SwiftSourcesInfo = provider(
    doc = "The Swift files of a swift_library and of its deps.",
    fields = {"files": "depset of the Swift files"},
)

def _swift_sources_aspect_impl(target, ctx):
    own = [f for f in getattr(ctx.rule.files, "srcs", []) if f.extension == "swift"]
    deps = [
        dep[SwiftSourcesInfo].files
        for dep in getattr(ctx.rule.attr, "deps", [])
        if SwiftSourcesInfo in dep
    ]
    return [SwiftSourcesInfo(files = depset(own, transitive = deps))]

_swift_sources_aspect = aspect(
    implementation = _swift_sources_aspect_impl,
    attr_aspects = ["deps"],
)

def _swift_sources_impl(ctx):
    files = depset(transitive = [dep[SwiftSourcesInfo].files for dep in ctx.attr.deps])
    under = [f for f in files.to_list() if f.short_path.startswith(ctx.attr.folder + "/")]
    return [DefaultInfo(files = depset(under))]

swift_sources = rule(
    implementation = _swift_sources_impl,
    doc = "The Swift files under `folder` of `deps` and every module they import.",
    attrs = {
        "deps": attr.label_list(aspects = [_swift_sources_aspect]),
        "folder": attr.string(mandatory = True, doc = "The folder, from the top of the repository."),
    },
)
