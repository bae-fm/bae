# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""The bridge's cargo features in each bridge configuration."""

BRIDGE_FEATURES = {
    "macos": "oauth-providers,cloudkit,cast,dev-reset,test-keyring,memory-storage",
    "macos_opt": "oauth-providers,cloudkit,cast,dev-reset",
    "macos_release": "oauth-providers,cloudkit,cast",
    "macos_baeium_release": "cast",
    "ios": "oauth-providers,cloudkit,cast,test-keyring",
    "ios_opt": "oauth-providers,cloudkit,cast",
    "android": "oauth-providers,cast",
    "phone_host": "oauth-providers,cast,memory-storage",
    "phone_host_linux": "oauth-providers,cast,memory-storage",
}
