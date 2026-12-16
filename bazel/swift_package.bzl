"""Swift package products whose sources do not use bae's edition or kind."""

load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("@rules_swift//swift:providers.bzl", "SwiftInfo")

def _package_configuration(_settings, _attr):
    return {
        "//bazel/macos:edition": "bae",
        "//bazel/macos:kind": "dev",
    }

_package_transition = transition(
    implementation = _package_configuration,
    inputs = [],
    outputs = ["//bazel/macos:edition", "//bazel/macos:kind"],
)

def _swift_package_impl(ctx):
    product = ctx.attr.deps[0]
    return [product[DefaultInfo], product[CcInfo], product[SwiftInfo]]

edition_independent_swift_package = rule(
    implementation = _swift_package_impl,
    doc = "Shares a Swift package product across editions and kinds at the same platform and compiler settings.",
    attrs = {
        "deps": attr.label(mandatory = True, providers = [CcInfo, SwiftInfo], cfg = _package_transition),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)
