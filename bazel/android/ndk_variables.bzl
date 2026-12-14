"""Make variables that name folders of the NDK of the platform that runs
Android's build, for the environment of the build scripts that read them
(MODULE.bazel, ANDROID_BINDGEN). A label names one file or target, and clang
takes folders."""

def _ndk_variables_impl(ctx):
    return [platform_common.TemplateVariableInfo({"ANDROID_NDK_CLANG": ctx.attr.clang})]

ndk_variables = rule(
    implementation = _ndk_variables_impl,
    attrs = {
        "clang": attr.string(mandatory = True, doc = "The NDK's clang folder, from the execution root."),
    },
)
