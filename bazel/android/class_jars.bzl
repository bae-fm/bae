"""The class jars of the app's own Kotlin, without the jars of its libraries.

The rule follows deps and exports down from `libraries` and takes the class
jars of each library that Gazelle writes for a source folder of bae-android
(apps/bae-android/BUILD.bazel), so a check that reads the app's classes sees every
folder without a list of them.
"""

load("@rules_java//java/common:java_info.bzl", "JavaInfo")

_ClassJarsInfo = provider(
    doc = "The class jars of the source folders' libraries at and below a target.",
    fields = {"jars": "depset of File"},
)

def _class_jars_aspect_impl(target, ctx):
    label = target.label
    own = []
    if (JavaInfo in target and not label.repo_name and
        label.package.startswith("apps/bae-android/") and "/src/" in label.package):
        own = [output.class_jar for output in target[JavaInfo].java_outputs]
    below = [
        dep[_ClassJarsInfo].jars
        for attr in ("deps", "exports")
        for dep in getattr(ctx.rule.attr, attr, [])
        if _ClassJarsInfo in dep
    ]
    return [_ClassJarsInfo(jars = depset(own, transitive = below))]

_class_jars_aspect = aspect(
    implementation = _class_jars_aspect_impl,
    attr_aspects = ["deps", "exports"],
)

def _class_jars_impl(ctx):
    return [DefaultInfo(files = depset(transitive = [
        library[_ClassJarsInfo].jars
        for library in ctx.attr.libraries
    ]))]

class_jars = rule(
    implementation = _class_jars_impl,
    attrs = {"libraries": attr.label_list(aspects = [_class_jars_aspect])},
)
