# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""The Mac configurations that share a Rust library and its dependencies."""

MAC_BRIDGE_CRATE_CONFIGS = {
    "//core/bae-audio:bae-audio": {
        "macos_baeium_release": "macos_release",
        "macos_release_exports": "macos",
        "macos_baeium_release_exports": "macos"
    },
    "//core/bae-audio-http:bae-audio-http": {
        "macos_release_exports": "macos"
    },
    "//bae-bridge/album-grid:bae-bridge-album-grid": {
        "macos": "dev",
        "macos_baeium_release": "macos_release",
        "macos_baeium_release_exports": "macos_release_exports"
    },
    "//bae-bridge/motion:bae-bridge-motion": {
        "macos": "dev",
        "macos_baeium_release": "macos_release",
        "macos_baeium_release_exports": "macos_release_exports"
    },
    "//core/bae-catalogs:bae-catalogs": {
        "macos_release_exports": "macos"
    },
    "//tools/bae-desktop-cfg:bae-desktop-cfg": {
        "macos": "dev",
        "macos_release": "dev",
        "macos_baeium_release": "dev",
        "macos_release_exports": "dev",
        "macos_baeium_release_exports": "dev"
    },
    "//core/bae-diagnostics:bae-diagnostics": {
        "macos_release_exports": "macos"
    },
    "//tools/bae-fragments-build:bae-fragments-build": {
        "macos": "dev",
        "macos_baeium_release": "macos_release",
        "macos_release_exports": "dev",
        "macos_baeium_release_exports": "dev"
    },
    "//core/bae-identify:bae-identify": {
        "macos_release_exports": "macos"
    },
    "//core/bae-local-cache:bae-local-cache": {
        "macos_release_exports": "macos"
    },
    "//core/bae-local-discovery:bae-local-discovery": {
        "macos_release_exports": "macos"
    },
    "//core/bae-members:bae-members": {
        "macos_release_exports": "macos"
    },
    "//core/bae-mirror:bae-mirror": {
        "macos": "dev",
        "macos_release": "dev",
        "macos_baeium_release": "dev",
        "macos_release_exports": "dev",
        "macos_baeium_release_exports": "dev"
    },
    "//core/bae-networks:bae-networks": {
        "macos_release_exports": "macos"
    },
    "//core/bae-pictures:bae-pictures": {
        "macos_release_exports": "macos"
    },
    "//core/bae-records:bae-records": {
        "macos_release_exports": "macos"
    },
    "//tools/bae-schema-manifest:bae-schema-manifest": {
        "macos": "dev",
        "macos_baeium_release": "macos_release",
        "macos_release_exports": "dev",
        "macos_baeium_release_exports": "dev"
    },
    "//core/bae-store:bae-store": {
        "macos_release_exports": "macos"
    },
    "//core/bae-sync-status:bae-sync-status": {
        "macos_release_exports": "macos"
    },
    "//core/bae-text:bae-text": {
        "macos": "dev",
        "macos_baeium_release": "macos_release",
        "macos_release_exports": "dev",
        "macos_baeium_release_exports": "dev"
    },
    "//core/bae-track-audio:bae-track-audio": {
        "macos_release_exports": "macos"
    },
    "//core/bae-types:bae-types": {
        "macos_baeium_release": "macos_release",
        "macos_release_exports": "macos",
        "macos_baeium_release_exports": "macos"
    },
    "//core/bae-util:bae-util": {
        "macos_baeium_release": "macos_release",
        "macos_release_exports": "macos",
        "macos_baeium_release_exports": "macos"
    }
}
