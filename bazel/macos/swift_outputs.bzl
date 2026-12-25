"""What the compiles of the Mac and iPhone apps' Swift modules write for bae's
checks.

rules_swift's swift_library writes an index store and the strings of its
compile into the output groups `swift_index_store` and `swift_localized_strings`
of its own target, when the module's features turn them on
(bazel/macos/swift.bzl, bazel/ios/swift.bzl, apps/BaeKit/swift.bzl), and no
output group reaches the targets that depend on the module. `swift_outputs`
gathers the one group of every module under its `deps`, so that a check reads
the compiles of the whole app as one input.
"""

load("//bazel:platform_independent.bzl", "platform_independent")

SwiftOutputsInfo = provider(
    doc = "The files of one output group of a swift_library and of its deps.",
    fields = {"files": "depset of the files"},
)

def _make_aspect(group):
    def impl(target, ctx):
        own = []
        if OutputGroupInfo in target and hasattr(target[OutputGroupInfo], group):
            own = getattr(target[OutputGroupInfo], group).to_list()
        deps = [
            dep[SwiftOutputsInfo].files
            for dep in getattr(ctx.rule.attr, "deps", [])
            if SwiftOutputsInfo in dep
        ]
        return [SwiftOutputsInfo(files = depset(own, transitive = deps))]

    return aspect(implementation = impl, attr_aspects = ["deps"])

_index_store_aspect = _make_aspect("swift_index_store")
_localized_strings_aspect = _make_aspect("swift_localized_strings")

def _impl(ctx):
    files = depset(transitive = [dep[SwiftOutputsInfo].files for dep in ctx.attr.deps])
    return [DefaultInfo(files = files)]

swift_index_stores = rule(
    implementation = _impl,
    doc = "The index store of every Swift module of `deps` and of the modules they import.",
    cfg = platform_independent,
    attrs = {"deps": attr.label_list(aspects = [_index_store_aspect])},
)

swift_localized_strings = rule(
    implementation = _impl,
    doc = "The localizable strings that the compile of every Swift module of `deps` and of the modules they import found.",
    cfg = platform_independent,
    attrs = {
        "by_edition": attr.bool(default = True, doc = "Read by the transition: baeium compiles other strings."),
        "deps": attr.label_list(aspects = [_localized_strings_aspect]),
    },
)
