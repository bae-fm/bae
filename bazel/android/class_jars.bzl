"""The class jars that libraries compile, without their dependencies' jars."""

load("@rules_java//java/common:java_info.bzl", "JavaInfo")

def _class_jars_impl(ctx):
    jars = [
        output.class_jar
        for library in ctx.attr.libraries
        for output in library[JavaInfo].java_outputs
    ]
    return [DefaultInfo(files = depset(jars))]

class_jars = rule(
    implementation = _class_jars_impl,
    attrs = {"libraries": attr.label_list(providers = [JavaInfo])},
)
