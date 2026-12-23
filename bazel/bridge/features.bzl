"""The Swift conditions that a bridge's cargo features set."""

load("//bazel/config:features.bzl", "BRIDGE_FEATURES")

# The Mac bridge's feature set, selected by the app's edition, kind and mode.
MACOS_BRIDGE_CONFIGS = {
    "//bazel/macos:release_bae": "macos_release_exports",
    "//bazel/macos:release_bae_optimized": "macos_release",
    "//bazel/macos:release_baeium": "macos_baeium_release_exports",
    "//bazel/macos:release_baeium_optimized": "macos_baeium_release",
    "//bazel/macos:dev_optimized": "macos_opt",
    "//conditions:default": "macos",
}

# The Swift compilation condition of each feature that the apps' code tests
# with #if, as build-macos.sh writes them into Features.xcconfig.
_SWIFT_CONDITIONS = {
    "cloudkit": "BAE_CLOUDKIT",
    "dev-reset": "BAE_DEV_RESET",
    "oauth-providers": "BAE_OAUTH_PROVIDERS",
    "test-keyring": "BAE_TEST_KEYRING",
}

def platform_condition_copts(platform):
    """The swiftc flags of a platform's bridge features, which are fewer in an
    optimized build and in the Mac's release builds.

    Args:
        platform: the bridge's configuration in BRIDGE_FEATURES: macos or ios.

    Returns:
        A select of swift_condition_copts() over the build's kind and edition
        (//bazel/macos:release_bae) and compilation mode.
    """
    if platform == "macos":
        return select({
            condition: swift_condition_copts(BRIDGE_FEATURES[config])
            for condition, config in MACOS_BRIDGE_CONFIGS.items()
        })
    return select({
        "//bazel:optimized": swift_condition_copts(BRIDGE_FEATURES[platform + "_opt"]),
        "//conditions:default": swift_condition_copts(BRIDGE_FEATURES[platform]),
    })

def swift_condition_copts(features):
    """The swiftc flags that define the conditions of a bridge's features.

    Args:
        features: the bridge's cargo features, comma-separated, as
            //bazel/config:features.bzl's BRIDGE_FEATURES gives them.

    Returns:
        A `-D<condition>` flag for each feature that has a condition.
    """
    return ["-D" + _SWIFT_CONDITIONS[f] for f in features.split(",") if f in _SWIFT_CONDITIONS]
