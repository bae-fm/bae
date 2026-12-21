# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""Each member crate's targets: each target's root file, and whether
the target is a test, a bench or an example, code that never ships."""

RUST_TARGETS = {
    "core/bae-app-base": {
        "core/bae-app-base/build.rs": False,
        "core/bae-app-base/examples/restore_bench.rs": True,
        "core/bae-app-base/examples/sync_bench.rs": True,
        "core/bae-app-base/src/lib.rs": False,
        "core/bae-app-base/tests/integration/main.rs": True,
        "core/bae-app-base/tests/test_playback_cpu.rs": True,
    },
    "core/bae-app-desktop": {
        "core/bae-app-desktop/src/lib.rs": False,
    },
    "core/bae-app-dir": {
        "core/bae-app-dir/src/lib.rs": False,
    },
    "core/bae-audio": {
        "core/bae-audio/build.rs": False,
        "core/bae-audio/src/lib.rs": False,
    },
    "core/bae-audio-http": {
        "core/bae-audio-http/src/lib.rs": False,
    },
    "bae-bridge": {
        "bae-bridge/build.rs": False,
        "bae-bridge/src/lib.rs": False,
        "bae-bridge/tests/integration/main.rs": True,
    },
    "bae-bridge/albums": {
        "bae-bridge/albums/build.rs": False,
        "bae-bridge/albums/src/lib.rs": False,
    },
    "bae-bridge/editing": {
        "bae-bridge/editing/build.rs": False,
        "bae-bridge/editing/src/lib.rs": False,
    },
    "bae-bridge/import": {
        "bae-bridge/import/build.rs": False,
        "bae-bridge/import/src/lib.rs": False,
        "bae-bridge/import/tests/integration/main.rs": True,
    },
    "bae-bridge/people": {
        "bae-bridge/people/build.rs": False,
        "bae-bridge/people/src/lib.rs": False,
    },
    "bae-bridge/playback": {
        "bae-bridge/playback/build.rs": False,
        "bae-bridge/playback/src/lib.rs": False,
    },
    "bae-bridge/playlists": {
        "bae-bridge/playlists/build.rs": False,
        "bae-bridge/playlists/src/lib.rs": False,
    },
    "bae-bridge/search": {
        "bae-bridge/search/build.rs": False,
        "bae-bridge/search/src/lib.rs": False,
    },
    "bae-bridge/settings": {
        "bae-bridge/settings/build.rs": False,
        "bae-bridge/settings/src/lib.rs": False,
        "bae-bridge/settings/tests/integration/main.rs": True,
    },
    "bae-bridge/shared": {
        "bae-bridge/shared/build.rs": False,
        "bae-bridge/shared/src/lib.rs": False,
    },
    "bae-bridge/sync": {
        "bae-bridge/sync/build.rs": False,
        "bae-bridge/sync/src/lib.rs": False,
    },
    "bae-bridge/transfers": {
        "bae-bridge/transfers/build.rs": False,
        "bae-bridge/transfers/src/lib.rs": False,
    },
    "core/bae-cast": {
        "core/bae-cast/build.rs": False,
        "core/bae-cast/src/lib.rs": False,
    },
    "core/bae-catalogs": {
        "core/bae-catalogs/src/lib.rs": False,
    },
    "tools/bae-desktop-cfg": {
        "tools/bae-desktop-cfg/src/lib.rs": False,
    },
    "core/bae-diagnostics": {
        "core/bae-diagnostics/src/lib.rs": False,
    },
    "tools/bae-fragments-build": {
        "tools/bae-fragments-build/src/bin/sql_only_columns.rs": False,
        "tools/bae-fragments-build/src/lib.rs": False,
    },
    "tools/bae-gen": {
        "tools/bae-gen/src/lib.rs": False,
    },
    "apps/bae-gpui": {
        "apps/bae-gpui/src/lib.rs": False,
        "apps/bae-gpui/src/main.rs": False,
    },
    "core/bae-identify": {
        "core/bae-identify/build.rs": False,
        "core/bae-identify/src/lib.rs": False,
    },
    "core/bae-import": {
        "core/bae-import/src/lib.rs": False,
    },
    "core/bae-import/base": {
        "core/bae-import/base/src/lib.rs": False,
    },
    "core/bae-import/list": {
        "core/bae-import/list/build.rs": False,
        "core/bae-import/list/src/lib.rs": False,
    },
    "core/bae-import/tables": {
        "core/bae-import/tables/build.rs": False,
        "core/bae-import/tables/src/lib.rs": False,
    },
    "tools/bae-loc": {
        "tools/bae-loc/src/bin/loc-gen.rs": False,
        "tools/bae-loc/src/lib.rs": False,
    },
    "core/bae-local-cache": {
        "core/bae-local-cache/build.rs": False,
        "core/bae-local-cache/src/lib.rs": False,
    },
    "core/bae-mcp": {
        "core/bae-mcp/build.rs": False,
        "core/bae-mcp/src/lib.rs": False,
    },
    "core/bae-members": {
        "core/bae-members/build.rs": False,
        "core/bae-members/src/lib.rs": False,
    },
    "core/bae-mirror": {
        "core/bae-mirror/src/lib.rs": False,
    },
    "core/bae-pictures": {
        "core/bae-pictures/build.rs": False,
        "core/bae-pictures/src/lib.rs": False,
    },
    "core/bae-playback": {
        "core/bae-playback/build.rs": False,
        "core/bae-playback/src/lib.rs": False,
    },
    "core/bae-preferences": {
        "core/bae-preferences/build.rs": False,
        "core/bae-preferences/src/lib.rs": False,
    },
    "core/bae-records": {
        "core/bae-records/build.rs": False,
        "core/bae-records/src/lib.rs": False,
    },
    "tools/bae-schema-manifest": {
        "tools/bae-schema-manifest/src/lib.rs": False,
    },
    "core/bae-store": {
        "core/bae-store/build.rs": False,
        "core/bae-store/src/lib.rs": False,
    },
    "core/bae-subsonic": {
        "core/bae-subsonic/build.rs": False,
        "core/bae-subsonic/src/lib.rs": False,
        "core/bae-subsonic/tests/server/main.rs": True,
    },
    "core/bae-sync-status": {
        "core/bae-sync-status/build.rs": False,
        "core/bae-sync-status/src/lib.rs": False,
    },
    "tools/bae-theme": {
        "tools/bae-theme/src/bin/theme-gen.rs": False,
        "tools/bae-theme/src/lib.rs": False,
    },
    "core/bae-track-audio": {
        "core/bae-track-audio/build.rs": False,
        "core/bae-track-audio/src/lib.rs": False,
    },
    "core/bae-transfers": {
        "core/bae-transfers/build.rs": False,
        "core/bae-transfers/src/lib.rs": False,
    },
    "core/bae-types": {
        "core/bae-types/src/lib.rs": False,
    },
    "tools/bae-uniffi-bindgen": {
        "tools/bae-uniffi-bindgen/src/main.rs": False,
        "tools/bae-uniffi-bindgen/src/screen_fields.rs": False,
    },
    "core/bae-util": {
        "core/bae-util/build.rs": False,
        "core/bae-util/src/lib.rs": False,
    },
    "core/bae-views": {
        "core/bae-views/build.rs": False,
        "core/bae-views/src/lib.rs": False,
    },
}
