# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""The Mac bridge configurations that share a Rust library and its dependencies."""

MAC_BRIDGE_CRATE_CONFIGS = {
    "//core/bae-audio:bae-audio": {
        "macos_baeium_release": "macos_release"
    },
    "//tools/bae-desktop-cfg:bae-desktop-cfg": {
        "macos_release": "macos",
        "macos_baeium_release": "macos"
    },
    "//tools/bae-fragments-build:bae-fragments-build": {
        "macos_baeium_release": "macos_release"
    },
    "//core/bae-mirror:bae-mirror": {
        "macos_release": "macos",
        "macos_baeium_release": "macos"
    },
    "//tools/bae-schema-manifest:bae-schema-manifest": {
        "macos_baeium_release": "macos_release"
    },
    "//core/bae-types:bae-types": {
        "macos_baeium_release": "macos_release"
    },
    "//core/bae-util:bae-util": {
        "macos_baeium_release": "macos_release"
    }
}
