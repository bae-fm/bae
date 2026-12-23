"""The toolchain that puts a step on the platform of Android's build.

A step that runs the NDK's tools runs on the platform that
//bazel/android:android_exec names, and a toolchain is what selects a step's
platform. This one has no files. The Android SDK's toolchain selects the same
platform, but it also builds the SDK's Java tools for each configuration that
asks for it, such as each bridge's.
"""

def _build_platform_impl(_ctx):
    return [platform_common.ToolchainInfo()]

build_platform = rule(implementation = _build_platform_impl)
