"""Stage the board assets for GPUI Rust compilation."""

def _gpui_theme_assets_impl(ctx):
    outputs = []
    for asset in ctx.files.assets:
        folder = asset.dirname.split("/")[-1]
        output = ctx.actions.declare_file("generated/gpui/assets/{}/{}".format(folder, asset.basename))
        ctx.actions.symlink(output = output, target_file = asset)
        outputs.append(output)
    return DefaultInfo(files = depset(outputs))

gpui_theme_assets = rule(
    implementation = _gpui_theme_assets_impl,
    attrs = {
        "assets": attr.label_list(allow_files = True, mandatory = True),
    },
)
