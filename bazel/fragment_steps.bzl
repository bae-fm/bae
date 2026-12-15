# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""The build step of each crate that runs bae-fragments-build's, whose
output folder holds the fragments the crate hands on."""

FRAGMENT_STEPS = [
    "//bae-bridge/albums:build_script",
    "//bae-bridge/import:build_script",
    "//bae-bridge/people:build_script",
    "//bae-bridge/playback:build_script",
    "//bae-bridge/playlists:build_script",
    "//bae-bridge/search:build_script",
    "//bae-bridge/settings:build_script",
    "//bae-bridge/shared:build_script",
    "//bae-bridge/sync:build_script",
    "//bae-bridge/transfers:build_script",
    "//bae-bridge:build_script",
    "//core/bae-app-base:build_script",
    "//core/bae-import/list:build_script",
    "//core/bae-import/tables:build_script",
    "//core/bae-local-cache:build_script",
    "//core/bae-mcp:build_script",
    "//core/bae-members:build_script",
    "//core/bae-playback:build_script",
    "//core/bae-preferences:build_script",
    "//core/bae-records:build_script",
    "//core/bae-store:build_script",
    "//core/bae-subsonic:build_script",
    "//core/bae-sync-status:build_script",
    "//core/bae-transfers:build_script",
    "//core/bae-views:build_script",
]
