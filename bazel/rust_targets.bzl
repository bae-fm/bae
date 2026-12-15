# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""Each member crate's targets: each target's root file, and whether
the target is a test, a bench or an example, code that never ships."""

RUST_TARGETS = {
    "bae-app-base": {
        "bae-app-base/build.rs": False,
        "bae-app-base/examples/restore_bench.rs": True,
        "bae-app-base/examples/sync_bench.rs": True,
        "bae-app-base/src/lib.rs": False,
        "bae-app-base/tests/integration/main.rs": True,
        "bae-app-base/tests/test_playback_cpu.rs": True,
    },
    "bae-app-desktop": {
        "bae-app-desktop/src/lib.rs": False,
    },
    "bae-app-dir": {
        "bae-app-dir/src/lib.rs": False,
    },
    "bae-audio": {
        "bae-audio/build.rs": False,
        "bae-audio/src/lib.rs": False,
    },
    "bae-audio-http": {
        "bae-audio-http/src/lib.rs": False,
    },
    "bae-bridge": {
        "bae-bridge/build.rs": False,
        "bae-bridge/src/lib.rs": False,
        "bae-bridge/tests/integration/main.rs": True,
    },
    "bae-bridge-albums": {
        "bae-bridge-albums/build.rs": False,
        "bae-bridge-albums/src/lib.rs": False,
    },
    "bae-bridge-editing": {
        "bae-bridge-editing/build.rs": False,
        "bae-bridge-editing/src/lib.rs": False,
    },
    "bae-bridge-import": {
        "bae-bridge-import/build.rs": False,
        "bae-bridge-import/src/lib.rs": False,
        "bae-bridge-import/tests/integration/main.rs": True,
    },
    "bae-bridge-people": {
        "bae-bridge-people/build.rs": False,
        "bae-bridge-people/src/lib.rs": False,
    },
    "bae-bridge-playback": {
        "bae-bridge-playback/build.rs": False,
        "bae-bridge-playback/src/lib.rs": False,
    },
    "bae-bridge-playlists": {
        "bae-bridge-playlists/build.rs": False,
        "bae-bridge-playlists/src/lib.rs": False,
    },
    "bae-bridge-search": {
        "bae-bridge-search/build.rs": False,
        "bae-bridge-search/src/lib.rs": False,
    },
    "bae-bridge-settings": {
        "bae-bridge-settings/build.rs": False,
        "bae-bridge-settings/src/lib.rs": False,
        "bae-bridge-settings/tests/integration/main.rs": True,
    },
    "bae-bridge-shared": {
        "bae-bridge-shared/build.rs": False,
        "bae-bridge-shared/src/lib.rs": False,
    },
    "bae-bridge-sync": {
        "bae-bridge-sync/build.rs": False,
        "bae-bridge-sync/src/lib.rs": False,
    },
    "bae-bridge-transfers": {
        "bae-bridge-transfers/build.rs": False,
        "bae-bridge-transfers/src/lib.rs": False,
    },
    "bae-cast": {
        "bae-cast/build.rs": False,
        "bae-cast/src/lib.rs": False,
    },
    "bae-catalogs": {
        "bae-catalogs/src/lib.rs": False,
    },
    "bae-desktop-cfg": {
        "bae-desktop-cfg/src/lib.rs": False,
    },
    "bae-diagnostics": {
        "bae-diagnostics/src/lib.rs": False,
    },
    "bae-fragments-build": {
        "bae-fragments-build/src/bin/sql_only_columns.rs": False,
        "bae-fragments-build/src/lib.rs": False,
    },
    "bae-gen": {
        "bae-gen/src/lib.rs": False,
    },
    "bae-identify": {
        "bae-identify/build.rs": False,
        "bae-identify/src/lib.rs": False,
    },
    "bae-import": {
        "bae-import/src/lib.rs": False,
    },
    "bae-import-base": {
        "bae-import-base/src/lib.rs": False,
    },
    "bae-import-list": {
        "bae-import-list/build.rs": False,
        "bae-import-list/src/lib.rs": False,
    },
    "bae-import-tables": {
        "bae-import-tables/build.rs": False,
        "bae-import-tables/src/lib.rs": False,
    },
    "bae-loc": {
        "bae-loc/src/bin/loc-gen.rs": False,
        "bae-loc/src/lib.rs": False,
    },
    "bae-local-cache": {
        "bae-local-cache/build.rs": False,
        "bae-local-cache/src/lib.rs": False,
    },
    "bae-mcp": {
        "bae-mcp/build.rs": False,
        "bae-mcp/src/lib.rs": False,
    },
    "bae-members": {
        "bae-members/build.rs": False,
        "bae-members/src/lib.rs": False,
    },
    "bae-mirror": {
        "bae-mirror/src/lib.rs": False,
    },
    "bae-pictures": {
        "bae-pictures/build.rs": False,
        "bae-pictures/src/lib.rs": False,
    },
    "bae-playback": {
        "bae-playback/build.rs": False,
        "bae-playback/src/lib.rs": False,
    },
    "bae-preferences": {
        "bae-preferences/build.rs": False,
        "bae-preferences/src/lib.rs": False,
    },
    "bae-records": {
        "bae-records/build.rs": False,
        "bae-records/src/lib.rs": False,
    },
    "bae-schema-manifest": {
        "bae-schema-manifest/src/lib.rs": False,
    },
    "bae-store": {
        "bae-store/build.rs": False,
        "bae-store/src/lib.rs": False,
    },
    "bae-subsonic": {
        "bae-subsonic/build.rs": False,
        "bae-subsonic/src/lib.rs": False,
        "bae-subsonic/tests/server/main.rs": True,
    },
    "bae-sync-status": {
        "bae-sync-status/build.rs": False,
        "bae-sync-status/src/lib.rs": False,
    },
    "bae-theme": {
        "bae-theme/src/bin/theme-gen.rs": False,
        "bae-theme/src/lib.rs": False,
    },
    "bae-track-audio": {
        "bae-track-audio/build.rs": False,
        "bae-track-audio/src/lib.rs": False,
    },
    "bae-transfers": {
        "bae-transfers/build.rs": False,
        "bae-transfers/src/lib.rs": False,
    },
    "bae-types": {
        "bae-types/src/lib.rs": False,
    },
    "bae-uniffi-bindgen": {
        "bae-uniffi-bindgen/src/main.rs": False,
        "bae-uniffi-bindgen/src/screen_fields.rs": False,
    },
    "bae-util": {
        "bae-util/build.rs": False,
        "bae-util/src/lib.rs": False,
    },
    "bae-views": {
        "bae-views/build.rs": False,
        "bae-views/src/lib.rs": False,
    },
}
