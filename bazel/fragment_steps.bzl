# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""The build step of each crate that runs bae-fragments-build's, whose
output folder holds the fragments the crate hands on."""

FRAGMENT_STEPS = [
    "//bae-app-base:build_script",
    "//bae-bridge-albums:build_script",
    "//bae-bridge-import:build_script",
    "//bae-bridge-people:build_script",
    "//bae-bridge-playback:build_script",
    "//bae-bridge-playlists:build_script",
    "//bae-bridge-search:build_script",
    "//bae-bridge-settings:build_script",
    "//bae-bridge-shared:build_script",
    "//bae-bridge-sync:build_script",
    "//bae-bridge-transfers:build_script",
    "//bae-bridge:build_script",
    "//bae-import-list:build_script",
    "//bae-import-tables:build_script",
    "//bae-local-cache:build_script",
    "//bae-mcp:build_script",
    "//bae-members:build_script",
    "//bae-playback:build_script",
    "//bae-preferences:build_script",
    "//bae-records:build_script",
    "//bae-store:build_script",
    "//bae-subsonic:build_script",
    "//bae-sync-status:build_script",
    "//bae-transfers:build_script",
    "//bae-views:build_script",
]
