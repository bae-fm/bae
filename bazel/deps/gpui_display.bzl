"""Run a GPUI test in a private Linux X11 or Wayland display."""

load(":gpui_shots.bzl", "gpui_renderer_test")

_LINUX_X86_64 = ["@platforms//os:linux", "@platforms//cpu:x86_64"]
_LAUNCHER = "//bazel/deps:gpui_display.sh"
_SWAY = "@gpui_displays//:usr/bin/sway"

def _display_args(display):
    if display not in ["x11", "wayland"]:
        fail("The GPUI display must be x11 or wayland.")
    return [display, "$(rootpath " + _SWAY + ")"]

def gpui_display_test(name, binary, display, args = [], data = [], **kwargs):
    gpui_renderer_test(
        name = name,
        binary = _LAUNCHER,
        args = _display_args(display) + ["$(rootpath " + binary + ")"] + args,
        data = [binary, _SWAY, "@gpui_displays//:runtime"] + data,
        target_compatible_with = _LINUX_X86_64,
        exec_compatible_with = _LINUX_X86_64,
        **kwargs
    )

def gpui_display_launcher_test(name, display):
    gpui_renderer_test(
        name = name,
        binary = ":gpui_display_test.sh",
        args = ["$(rootpath " + _LAUNCHER + ")"] + _display_args(display),
        data = [_LAUNCHER, _SWAY, "@gpui_displays//:runtime"],
        timeout = "short",
        target_compatible_with = _LINUX_X86_64,
        exec_compatible_with = _LINUX_X86_64,
    )
