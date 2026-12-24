"""Launch GPUI renderer tests with the pinned Linux runtime."""

load("@rules_shell//shell:sh_test.bzl", "sh_test")

def gpui_renderer_test(name, binary, args = [], data = [], **kwargs):
    manifest = "@gpui_vulkan//:lavapipe_manifest"
    sh_test(
        name = name,
        srcs = ["//bazel/deps:gpui_shots.sh"],
        args = ["$(rootpath " + binary + ")", "$(rootpath " + manifest + ")"] + args,
        data = [
            binary,
            manifest,
            "@gpui_vulkan//:runtime",
            "//bazel:libtest_filter.sh",
            "//bazel/deps:ffmpeg",
            "//bazel/deps:libvips",
        ] + data,
        **kwargs
    )
