"""Files that a bundle carries in its resources as they are."""

load("@rules_apple//apple:resources.bzl", "resources_common")

def _apple_verbatim_resources_impl(ctx):
    return [resources_common.bucketize_typed(
        ctx.files.srcs,
        bucket_type = "unprocessed",
        owner = str(ctx.label),
    )]

apple_verbatim_resources = rule(
    doc = """Files copied into a bundle's Resources folder unchanged.

rules_apple compiles each resource by its type, a string catalog
(.xcstrings) into .strings files among them, and has no attribute that copies
one as it is: a test that reads a catalog's JSON from its bundle names the
catalog here, in its library's `data`.""",
    implementation = _apple_verbatim_resources_impl,
    attrs = {
        "srcs": attr.label_list(allow_files = True, mandatory = True),
    },
)
