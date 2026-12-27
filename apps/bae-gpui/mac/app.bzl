"""The GPUI app as a Mac app, for the person's own Mac.

rules_apple's macos_application links its program itself, and the GPUI app's is
the one that rustc links, so the rule here lays out and signs the app
(stage_app.py). The program is a local release: a dev program, optimized, with
the settings of the Mac app's (//bazel/macos:local_release.bzl) and in its
bridge configuration, so that bae's crates compile once for the two apps.
"""

load("@apple_support//lib:apple_support.bzl", "apple_support")
load("//bazel/bridge:defs.bzl", "MAC_PROGRAM_INPUTS", "MAC_PROGRAM_OUTPUTS", "mac_program_settings")
load("//bazel/macos:local_release.bzl", "LOCAL_RELEASE_INPUTS", "LOCAL_RELEASE_OUTPUTS", "local_release_settings")

def _program_transition_impl(settings, _attr):
    return mac_program_settings(settings, "macos_opt") | local_release_settings(settings)

_program_transition = transition(
    implementation = _program_transition_impl,
    inputs = MAC_PROGRAM_INPUTS + LOCAL_RELEASE_INPUTS,
    outputs = MAC_PROGRAM_OUTPUTS + LOCAL_RELEASE_OUTPUTS,
)

def _gpui_mac_app_impl(ctx):
    name = ctx.label.name
    app = ctx.actions.declare_directory(name + "/bae-gpui.app")
    entitlements = ctx.actions.declare_file(name + "/entitlements.plist")
    archive = ctx.actions.declare_file(name + ".zip")
    program = ctx.executable.program
    [frameworks] = ctx.files.frameworks
    [icon] = {file.path[:file.path.index(".icon/") + len(".icon")]: None for file in ctx.files.icon}

    args = ctx.actions.args()
    args.add("--program", program)
    args.add("--frameworks", frameworks.path)
    args.add("--info-plist", ctx.file.info_plist)
    args.add("--icon", icon)
    args.add("--profile", ctx.file.provisioning_profile)
    args.add("--checker", ctx.file._checker)
    args.add("--app", app.path)
    args.add("--entitlements", entitlements)
    args.add("--archive", archive)
    apple_support.run(
        actions = ctx.actions,
        xcode_config = ctx.attr._xcode_config[apple_common.XcodeVersionConfig],
        apple_fragment = ctx.fragments.apple,
        executable = ctx.executable._stage,
        arguments = [args],
        inputs = [program, frameworks, ctx.file.info_plist, ctx.file.provisioning_profile, ctx.file._checker] + ctx.files.icon,
        outputs = [app, entitlements, archive],
        # actool and codesign reach services that the sandbox hides.
        execution_requirements = {"no-sandbox": "1"},
        mnemonic = "GpuiMacApp",
        progress_message = "Assembling and signing %{label}",
    )
    return [DefaultInfo(files = depset([archive]))]

gpui_mac_app = rule(
    doc = "The archive of the signed Mac app of a GPUI program, built as a local release.",
    implementation = _gpui_mac_app_impl,
    fragments = ["apple"],
    attrs = {
        "frameworks": attr.label(
            doc = "The native_libraries of the program: the dylibs that it loads.",
            cfg = _program_transition,
            mandatory = True,
        ),
        "icon": attr.label(
            doc = "The files of the app's .icon folder.",
            allow_files = True,
            mandatory = True,
        ),
        "info_plist": attr.label(allow_single_file = [".plist"], mandatory = True),
        "program": attr.label(
            cfg = _program_transition,
            executable = True,
            mandatory = True,
        ),
        "provisioning_profile": attr.label(allow_single_file = [".provisionprofile"], mandatory = True),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
        "_checker": attr.label(
            default = "//scripts:check-bundled-libraries.py",
            allow_single_file = True,
        ),
        "_stage": attr.label(
            default = "//apps/bae-gpui/mac:stage_app",
            executable = True,
            cfg = "exec",
        ),
    } | apple_support.action_required_attrs(),
)
