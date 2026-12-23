# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""The bridge's cargo features in each bridge configuration."""

BRIDGE_FEATURES = {
    "macos": "oauth-providers,cloudkit,cast,dev-reset,test-keyring,test-hooks",
    "macos_opt": "oauth-providers,cloudkit,cast,dev-reset",
    "macos_release": "oauth-providers,cloudkit,cast",
    "macos_baeium_release": "cast",
    "macos_release_exports": "oauth-providers,cloudkit,cast",
    "macos_baeium_release_exports": "cast",
    "ios": "oauth-providers,cloudkit,cast,test-keyring,test-hooks",
    "ios_opt": "oauth-providers,cloudkit,cast",
    "android": "oauth-providers,cast,test-hooks",
    "android_opt": "oauth-providers,cast",
    "android_baeium_opt": "cast",
    "phone_host": "oauth-providers,cast,memory-storage,test-hooks",
    "phone_host_linux": "oauth-providers,cast,memory-storage,test-hooks",
}
