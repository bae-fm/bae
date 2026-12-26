"""Launch GPUI renderer tests with the pinned Linux runtime."""

load("@rules_shell//shell:sh_test.bzl", "sh_test")

# The Vulkan driver a renderer test draws with.
_MANIFEST = "@gpui_vulkan//:lavapipe_manifest"

def gpui_renderer_args(binary):
    """The first arguments of the test that `gpui_renderer_test` makes of
    `binary`: the binary and the Vulkan driver's manifest. A target that
    repeats them names those files as data (gpui_renderer_data)."""
    return ["$(rootpath " + file + ")" for file in gpui_renderer_data(binary)]

def gpui_renderer_data(binary):
    """The files that `gpui_renderer_args` names."""
    return [binary, _MANIFEST]

def gpui_renderer_test(name, binary, args = [], data = [], **kwargs):
    sh_test(
        name = name,
        srcs = ["//bazel/deps:gpui_shots.sh"],
        args = gpui_renderer_args(binary) + args,
        data = gpui_renderer_data(binary) + [
            "@gpui_vulkan//:runtime",
            "//bazel:libtest_filter.sh",
            "//bazel/deps:ffmpeg",
            "//bazel/deps:libvips",
        ] + data,
        **kwargs
    )
