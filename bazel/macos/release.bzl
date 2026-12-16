"""The Mac app as the release ships it.

A release target is a Mac app, or a file made from one, built in the release's
configuration: the edition (`bae` or `baeium`), the kind `release` and the
compiler settings of its profile: `prod`, a shipped build, or `local`, a quick one. A rule here sets them on the whole graph
of its target with a transition, so that `bazel build //apps/bae-macos/bae:bae_release_prod`
builds what the release ships with no flag.
"""

load("@rules_apple//apple:providers.bzl", "AppleBundleInfo")

EDITION = "//bazel/macos:edition"
KIND = "//bazel/macos:kind"
_LTO = "@rules_rust//rust/settings:lto"
_CODEGEN_UNITS = "@rules_rust//rust/settings:codegen_units"
_PER_CRATE_FLAGS = "@rules_rust//rust/settings:per_crate_rustc_flag"

# The per-crate flags of a development build that the release does not take:
# debug assertions on, and no debug info for the third-party crates. The
# release keeps line tables in every crate, as Cargo's release profile does.
_DEVELOPMENT_ONLY = [
    "-Cdebug-assertions=on",
    "-Cdebuginfo=0",
]

# The compiler settings of each release profile. `prod` is what ships: fat LTO
# and one codegen unit make the smallest, fastest app and the slowest compile.
# `local` is a release build for a developer's own Mac: thin LTO and many
# codegen units let rustc use every core.
_PROFILES = {
    "local": struct(codegen_units = 64, lto = "thin"),
    "prod": struct(codegen_units = 1, lto = "fat"),
}

def _release_transition_impl(settings, attr):
    profile = _PROFILES[attr.profile]
    return {
        "//command_line_option:apple_generate_dsym": True,
        "//command_line_option:compilation_mode": "opt",
        EDITION: attr.edition,
        KIND: "release",
        _CODEGEN_UNITS: profile.codegen_units,
        _LTO: profile.lto,
        _PER_CRATE_FLAGS: [
            flag
            for flag in settings[_PER_CRATE_FLAGS]
            if not any([flag.endswith("@" + only) for only in _DEVELOPMENT_ONLY])
        ],
    }

def _release_features_transition_impl(_settings, attr):
    return {EDITION: attr.edition, KIND: "release"}

_release_transition = transition(
    implementation = _release_transition_impl,
    inputs = [_PER_CRATE_FLAGS],
    outputs = [
        "//command_line_option:apple_generate_dsym",
        "//command_line_option:compilation_mode",
        EDITION,
        KIND,
        _CODEGEN_UNITS,
        _LTO,
        _PER_CRATE_FLAGS,
    ],
)

# The edition and the kind pick the bridge's features, and so its exports. A
# target that reads the exports, such as the bindings, takes these two and
# leaves the optimization level, LTO and codegen units as the command has them.
_release_features_transition = transition(
    implementation = _release_features_transition_impl,
    inputs = [],
    outputs = [EDITION, KIND],
)

_COMMON_ATTRS = {
    "edition": attr.string(mandatory = True, values = ["bae", "baeium"]),
    "_allowlist_function_transition": attr.label(
        default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
    ),
}

def _release_app_impl(ctx):
    app = ctx.attr.app[0]
    return [
        app[AppleBundleInfo],
        app[OutputGroupInfo],
        DefaultInfo(files = depset([f for f in app[DefaultInfo].files.to_list() if f.extension == "zip"])),
    ]

release_app = rule(
    doc = """The Mac app `app` built as the release ships `edition`: its archive
is this target's one file, and its dSYM is in the `dsyms` output group.""",
    implementation = _release_app_impl,
    attrs = dict(
        _COMMON_ATTRS,
        profile = attr.string(
            mandatory = True,
            values = ["local", "prod"],
            doc = "`prod` builds what ships; `local` builds quickly, for a developer's own Mac.",
        ),
        app = attr.label(
            mandatory = True,
            providers = [AppleBundleInfo],
            cfg = _release_transition,
        ),
    ),
)

def _release_info_plist_impl(ctx):
    out = ctx.actions.declare_file(ctx.label.name + ".plist")
    args = ctx.actions.args()
    args.add(ctx.file.template)
    args.add(ctx.info_file)
    args.add(out)
    for key, value in ctx.attr.values.items():
        args.add("--set", "%s=%s" % (key, value))
    for old, new in ctx.attr.replacements.items():
        args.add("--replace", "%s=%s" % (old, new))
    ctx.actions.run(
        executable = ctx.executable._tool,
        arguments = [args],
        inputs = [ctx.file.template, ctx.info_file],
        outputs = [out],
        mnemonic = "ReleaseInfoPlist",
        progress_message = "Stamping %{label}",
    )
    return [DefaultInfo(files = depset([out]))]

release_info_plist = rule(
    doc = """The Info.plist of a release app: `template` with `values` set, the
version keys left out (the app's `version` sets them) and the stamps of
bazel/macos/workspace_status.sh, which a build with no `--stamp` leaves empty.""",
    implementation = _release_info_plist_impl,
    attrs = {
        "template": attr.label(allow_single_file = [".plist"], mandatory = True),
        "replacements": attr.string_dict(doc = "Each text to replace, with its new text, in every string."),
        "values": attr.string_dict(doc = "The keys to set, each as the string it is."),
        "_tool": attr.label(
            default = "//bazel/macos:stamp_info_plist",
            executable = True,
            cfg = "exec",
        ),
    },
)

def _release_features_files_impl(ctx):
    # A folder of the target's name keeps each edition's files at a path of
    # their own: every edition's bindings have the same names, and a test's
    # runfiles hold one file for each path.
    files = []
    for file in ctx.attr.src[0][DefaultInfo].files.to_list():
        path = ctx.label.name + "/" + file.basename
        link = ctx.actions.declare_directory(path) if file.is_directory else ctx.actions.declare_file(path)
        ctx.actions.symlink(output = link, target_file = file)
        files.append(link)
    return [DefaultInfo(files = depset(files))]

release_features_files = rule(
    doc = """The files of `src` built with the features of the release's `edition`
and the command's own compiler settings, which compile faster than the
release's, in a folder named as this target. The bridge's exports depend on its
features, not on its compiler settings, so a check of them reads these files.""",
    implementation = _release_features_files_impl,
    attrs = dict(_COMMON_ATTRS, src = attr.label(mandatory = True, cfg = _release_features_transition)),
)
