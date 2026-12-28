"""The bridge built for one platform, in that build's configuration.

A bridge build is one bridge script's cargo command (bazel/build_gen_config.py's
CONFIGS): bridge_library builds the bridge's library for the platform, with
//bazel/config:bridge set to the configuration whose features and
dependencies the crates select.
"""

load("@rules_cc//cc/common:cc_info.bzl", "CcInfo")
load("//bazel:platform_independent.bzl", "PLATFORM_OPTIONS")

# Every bridge names its own platform, so it sets each option that a platform
# sets. Bazel names a configuration's output folder by each option that differs
# from the command's, so an option left as an app or a test has it, such as the
# iOS CPUs that a test that builds for a device asks for, would compile the
# bridge once more for that app or test.
_OPTIONS = PLATFORM_OPTIONS.keys()

# The Mac app's edition and kind select the bridge configuration at the
# library boundary. The library's dependencies use that configuration.
_EDITION = "//bazel:edition"
_KIND = "//bazel:kind"

# Whether bae's own crates in the bridge compile optimized.
_OPTIMIZE = "//bazel:optimize_workspace_crates"

# The Mac app's build of its bridge, as bridge_library's attributes. The phones'
# bridge for the Android tests on a Mac and the GPUI app's Mac program build with
# it too, so that the crates that the bridge configuration does not change
# compile once for the three.
_MAC_APP_BUILD = {
    "apple_arch": "arm64",
    "apple_platform_type": "macos",
    "minimum_os": "15.0",
    "platform": Label("@apple_support//platforms:macos_arm64"),
}

# The build of a bridge for the Linux workers, which sets no Apple option.
_LINUX_BUILD = {"platform": Label("//bazel/platforms:linux_x86_64")}

def _bridge_transition_impl(settings, attr):
    out = {option: settings[option] for option in _OPTIONS}
    out["//bazel/config:bridge"] = attr.config
    out[_EDITION] = "bae"
    out[_KIND] = "dev"
    out[_OPTIMIZE] = attr.optimize

    # The APK, the unit tests and a direct build of the Kotlin bindings all
    # reach the Android bridge, and the Kotlin libraries and the tests reach the
    # phones' bridge for the test machine. One value for each bridge gives all
    # of them one configuration, so Bazel compiles the bridge once.
    out["//command_line_option:dynamic_mode"] = "off" if attr.config in ("android", "android_opt", "android_baeium_opt") else "default"
    if attr.platform:
        out["//command_line_option:platforms"] = [str(attr.platform)]
    if attr.apple_platform_type:
        # An app reaches this library through rules_apple's transition, and the
        # bindings' genrules reach it directly. Setting every option that
        # transition sets gives both one configuration, so Bazel compiles the
        # bridge once.
        cpu = {"ios": "ios_", "macos": "darwin_"}[attr.apple_platform_type] + attr.apple_arch
        out.update({
            "//command_line_option:apple_platform_type": attr.apple_platform_type,
            "//command_line_option:apple_split_cpu": attr.apple_arch,
            "//command_line_option:compiler": None,
            "//command_line_option:cpu": cpu,
            "//command_line_option:fission": [],
            "//command_line_option:grte_top": None,
            "//command_line_option:ios_multi_cpus": [],
            "//command_line_option:ios_minimum_os": attr.minimum_os if attr.apple_platform_type == "ios" else None,
            "//command_line_option:macos_minimum_os": attr.minimum_os if attr.apple_platform_type == "macos" else None,
            "//command_line_option:minimum_os_version": attr.minimum_os,
            "//command_line_option:tvos_minimum_os": None,
            "//command_line_option:watchos_minimum_os": None,
        })
    return out

_OUTPUTS = _OPTIONS + ["//bazel/config:bridge", _EDITION, _KIND, _OPTIMIZE]

_bridge_transition = transition(
    implementation = _bridge_transition_impl,
    inputs = _OPTIONS,
    outputs = _OUTPUTS,
)

MAC_PROGRAM_INPUTS = _OPTIONS
MAC_PROGRAM_OUTPUTS = _OUTPUTS

def mac_program_settings(settings, config):
    """The settings that a transition to a program for this Mac changes.

    Args:
        settings: the transition's settings.
        config: the bridge configuration of the program's crates.

    Returns:
        The changed settings, those of the Mac app's bridge in `config`.
    """
    return _bridge_transition_impl(settings, struct(config = config, optimize = False, **_MAC_APP_BUILD))

def _mac_program_transition_impl(settings, _attr):
    return mac_program_settings(settings, "dev")

# The configuration of a program for this Mac that links bae's crates as the
# workspace's tests do (bazel/mac.bzl).
mac_program_transition = transition(
    implementation = _mac_program_transition_impl,
    inputs = MAC_PROGRAM_INPUTS,
    outputs = MAC_PROGRAM_OUTPUTS,
)

def _bridge_library_impl(ctx):
    actual = ctx.attr.library[0] if type(ctx.attr.library) == "list" else ctx.attr.library
    files = actual[DefaultInfo].files
    if ctx.attr.components:
        files = depset(transitive = [component[DefaultInfo].files for component in ctx.attr.components])
    providers = [DefaultInfo(files = files)]
    if CcInfo in actual:
        providers.append(actual[CcInfo])
    return providers

bridge_library = rule(
    implementation = _bridge_library_impl,
    doc = """The bridge library `library`, built for `platform` in the bridge configuration `config`.

Its link information is `library`'s. Its files, whose uniffi metadata the
bindings generators read, are those of `components` when it names them, and
`library`'s when it names none.""",
    attrs = {
        "apple_arch": attr.string(doc = "The Apple architecture as rules_apple names it, such as sim_arm64."),
        "apple_platform_type": attr.string(values = ["", "ios", "macos"]),
        "components": attr.label_list(
            cfg = _bridge_transition,
            doc = "The crates of the bridge's components, when each is in a .rlib file of its own.",
        ),
        "config": attr.string(mandatory = True),
        "library": attr.label(mandatory = True, cfg = _bridge_transition),
        "minimum_os": attr.string(doc = "The Apple build's deployment target."),
        "optimize": attr.bool(
            doc = "Whether bae's own crates compile optimized. Development builds the third-party crates so already.",
        ),
        "platform": attr.label(),
        "_allowlist_function_transition": attr.label(
            default = "@bazel_tools//tools/allowlists/function_transition_allowlist",
        ),
    },
)

def mac_bridge_library(name, **kwargs):
    """A bridge_library that builds as the Mac app's bridge does, for the app's CPU.

    Args:
        name: the target's name.
        **kwargs: bridge_library's other attributes.
    """
    intel = Label("//bazel/platforms:is_macos_x86_64")
    cpu = {
        "apple_arch": select({
            intel: "x86_64",
            "//conditions:default": _MAC_APP_BUILD["apple_arch"],
        }),
        "platform": select({
            intel: Label("@apple_support//platforms:macos_x86_64"),
            "//conditions:default": _MAC_APP_BUILD["platform"],
        }),
    }
    bridge_library(name = name, **(_MAC_APP_BUILD | cpu | kwargs))

def phone_host_library(name, library):
    """The phones' bridge for the machine that runs Android's build and tests.

    The machine is the Mac or, under --config=box, Linux. android_exec names it:
    the target platform is the phone's for the Kotlin library that compiles the
    bindings and the machine's own for the tests, and both take one bridge.

    Args:
        name: the target's name.
        library: the bridge's shared library.
    """
    bridge_library(
        name = name,
        config = select({
            Label("//bazel/android:android_exec_linux"): "phone_host_linux",
            Label("//bazel/android:android_exec_macos"): "phone_host",
        }),
        library = library,
        **{
            attribute: select({
                Label("//bazel/android:android_exec_linux"): _LINUX_BUILD.get(attribute),
                Label("//bazel/android:android_exec_macos"): value,
            })
            for attribute, value in _MAC_APP_BUILD.items()
        }
    )

def generator_config(crate_roots, kind, features):
    """The command that writes a Swift generator's configuration.

    Args:
        crate_roots: the shell command that appends the generator's crate roots.
        kind: the bindings' kind, desktop or mobile.
        features: the bridge's cargo features, comma-separated.

    Returns:
        The genrule command, which runs //bazel/bridge:swift_cancellable.
    """
    return "$(execpath //bazel/bridge:swift_cancellable) %s %s $@ && %s" % (kind, features, crate_roots)
