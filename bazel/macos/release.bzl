"""The Mac app as the release ships it.

A release target is a Mac app, or a file made from one, built in the release's
configuration: the edition (`bae` or `baeium`), the kind `release` and the
release's compiler settings (bazel/release.bzl). A rule here sets them on the
whole graph of its target with a transition, so that `bazel build //apps/bae-macos/bae:bae_release_prod`
builds what the release ships with no flag. local_release.bzl has the
optimized dev app that a developer installs on their own Mac.
"""

load("@rules_apple//apple:providers.bzl", "AppleBundleInfo")
load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("//bazel:release.bzl", "EDITION", "KIND", "RELEASE_INPUTS", "RELEASE_OUTPUTS", "release_settings")

_CPUS = "//command_line_option:macos_cpus"

def _release_transition_impl(settings, attr):
    return release_settings(settings) | {
        EDITION: attr.edition,
        KIND: "release",
        _CPUS: [attr.cpu],
    }

def _release_features_transition_impl(_settings, attr):
    return {EDITION: attr.edition, KIND: "release"}

_release_transition = transition(
    implementation = _release_transition_impl,
    inputs = RELEASE_INPUTS,
    outputs = RELEASE_OUTPUTS + [EDITION, KIND, _CPUS],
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
    doc = """The Mac app `app` built as the release ships `edition` for the Macs
of one `cpu`: its archive is this target's one file, and its dSYM is in the
`dsyms` output group.

Each CPU has an app and a download of its own. A universal app would hold the
code of both, and so be nearly twice the size on every Mac.""",
    implementation = _release_app_impl,
    attrs = dict(
        _COMMON_ATTRS,
        app = attr.label(
            mandatory = True,
            providers = [AppleBundleInfo],
            cfg = _release_transition,
        ),
        cpu = attr.string(mandatory = True, values = ["arm64", "x86_64"]),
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
bazel/workspace_status.sh, which a build with no `--stamp` leaves empty.""",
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

def _release_features_libraries_impl(ctx):
    libraries = [
        library.static_library or library.pic_static_library
        for linker_input in ctx.attr.src[0][CcInfo].linking_context.linker_inputs.to_list()
        for library in linker_input.libraries
    ]

    # A folder of the target's name keeps each edition's libraries at paths of
    # their own, and the number keeps two crates' libraries of one name apart.
    files = []
    for number, library in enumerate([library for library in libraries if library]):
        link = ctx.actions.declare_file("%s/%d_%s" % (ctx.label.name, number, library.basename))
        ctx.actions.symlink(output = link, target_file = library)
        files.append(link)
    return [DefaultInfo(files = depset(files))]

release_features_libraries = rule(
    doc = """The libraries that an app links to use `src`, its crates' and those
of every crate below them, built as release_features_files builds them, in a
folder named as this target. They hold the compiled code of the whole graph.""",
    implementation = _release_features_libraries_impl,
    attrs = dict(
        _COMMON_ATTRS,
        src = attr.label(mandatory = True, providers = [CcInfo], cfg = _release_features_transition),
    ),
)
