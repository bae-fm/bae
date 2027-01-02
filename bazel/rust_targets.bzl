# Written by coven's tools/bazel-build-gen/gen.py from the Cargo manifests; do not edit.
"""Each member crate's targets: each target's root file, and whether
the target is a test, a bench or an example, code that never ships."""

RUST_TARGETS = {
    "core/bae-app-base": {
        "core/bae-app-base/build.rs": False,
        "core/bae-app-base/examples/restore_bench.rs": True,
        "core/bae-app-base/examples/sync_bench.rs": True,
        "core/bae-app-base/src/lib.rs": False,
        "core/bae-app-base/tests/growth/main.rs": True,
        "core/bae-app-base/tests/integration/main.rs": True,
        "core/bae-app-base/tests/measure.rs": True,
        "core/bae-app-base/tests/test_playback_cpu.rs": True,
    },
    "core/bae-app-desktop": {
        "core/bae-app-desktop/src/lib.rs": False,
    },
    "core/bae-app-dir": {
        "core/bae-app-dir/src/lib.rs": False,
    },
    "tools/bae-app-icon": {
        "tools/bae-app-icon/src/lib.rs": False,
        "tools/bae-app-icon/src/main.rs": False,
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
    "bae-bridge/album-grid": {
        "bae-bridge/album-grid/src/lib.rs": False,
    },
    "bae-bridge/albums": {
        "bae-bridge/albums/build.rs": False,
        "bae-bridge/albums/src/lib.rs": False,
        "bae-bridge/albums/tests/measure.rs": True,
    },
    "bae-bridge/editing": {
        "bae-bridge/editing/build.rs": False,
        "bae-bridge/editing/src/lib.rs": False,
    },
    "bae-bridge/import": {
        "bae-bridge/import/build.rs": False,
        "bae-bridge/import/src/lib.rs": False,
        "bae-bridge/import/tests/integration/main.rs": True,
        "bae-bridge/import/tests/integration/measure.rs": True,
    },
    "bae-bridge/motion": {
        "bae-bridge/motion/src/lib.rs": False,
    },
    "bae-bridge/people": {
        "bae-bridge/people/build.rs": False,
        "bae-bridge/people/src/lib.rs": False,
    },
    "bae-bridge/playback": {
        "bae-bridge/playback/build.rs": False,
        "bae-bridge/playback/src/lib.rs": False,
        "bae-bridge/playback/tests/measure.rs": True,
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
        "bae-bridge/transfers/tests/measure.rs": True,
    },
    "core/bae-cast": {
        "core/bae-cast/build.rs": False,
        "core/bae-cast/src/lib.rs": False,
    },
    "service/bae-catalog-job": {
        "service/bae-catalog-job/src/lib.rs": False,
        "service/bae-catalog-job/src/main.rs": False,
        "service/bae-catalog-job/tests/integration/main.rs": True,
    },
    "service/bae-catalog-service": {
        "service/bae-catalog-service/src/lib.rs": False,
    },
    "service/bae-catalog-worker": {
        "service/bae-catalog-worker/src/lib.rs": False,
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
        "apps/bae-gpui/src/native_crash_tests.rs": True,
        "apps/bae-gpui/tests/launch.rs": True,
    },
    "apps/bae-gpui/album-grid": {
        "apps/bae-gpui/album-grid/src/lib.rs": False,
    },
    "apps/bae-gpui/album-page": {
        "apps/bae-gpui/album-page/src/lib.rs": False,
    },
    "apps/bae-gpui/album-tracks": {
        "apps/bae-gpui/album-tracks/src/lib.rs": False,
    },
    "apps/bae-gpui/app-host": {
        "apps/bae-gpui/app-host/src/lib.rs": False,
        "apps/bae-gpui/app-host/tests/activity/main.rs": True,
        "apps/bae-gpui/app-host/tests/album_page/main.rs": True,
        "apps/bae-gpui/app-host/tests/app/main.rs": True,
        "apps/bae-gpui/app-host/tests/bae_app_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/buttons_choices/main.rs": True,
        "apps/bae-gpui/app-host/tests/candidates/main.rs": True,
        "apps/bae-gpui/app-host/tests/catalog/main.rs": True,
        "apps/bae-gpui/app-host/tests/editor/main.rs": True,
        "apps/bae-gpui/app-host/tests/image_loading/main.rs": True,
        "apps/bae-gpui/app-host/tests/import_commands/main.rs": True,
        "apps/bae-gpui/app-host/tests/import_stores/main.rs": True,
        "apps/bae-gpui/app-host/tests/import_window/main.rs": True,
        "apps/bae-gpui/app-host/tests/library_browse_app_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/library_kit_app_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/library_kit_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/library_setup/main.rs": True,
        "apps/bae-gpui/app-host/tests/library_stores/main.rs": True,
        "apps/bae-gpui/app-host/tests/lightbox_pick_list/main.rs": True,
        "apps/bae-gpui/app-host/tests/mac_components_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/media_session/main.rs": True,
        "apps/bae-gpui/app-host/tests/membership/main.rs": True,
        "apps/bae-gpui/app-host/tests/menu_bar/main.rs": True,
        "apps/bae-gpui/app-host/tests/menus_sheets_alerts/main.rs": True,
        "apps/bae-gpui/app-host/tests/notices_rows_steps/main.rs": True,
        "apps/bae-gpui/app-host/tests/panes/main.rs": True,
        "apps/bae-gpui/app-host/tests/people_works/main.rs": True,
        "apps/bae-gpui/app-host/tests/pictures_marks/main.rs": True,
        "apps/bae-gpui/app-host/tests/playback_panes_app_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/playback_panes_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/playback_queue/main.rs": True,
        "apps/bae-gpui/app-host/tests/release_editing_app_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/release_editing_tests/main.rs": True,
        "apps/bae-gpui/app-host/tests/scan_codes/main.rs": True,
        "apps/bae-gpui/app-host/tests/screen_reads/main.rs": True,
        "apps/bae-gpui/app-host/tests/sections_boxes/main.rs": True,
        "apps/bae-gpui/app-host/tests/settings/main.rs": True,
        "apps/bae-gpui/app-host/tests/settings_sync/main.rs": True,
        "apps/bae-gpui/app-host/tests/storage/main.rs": True,
        "apps/bae-gpui/app-host/tests/storage_transfers/main.rs": True,
        "apps/bae-gpui/app-host/tests/sync_setup/main.rs": True,
        "apps/bae-gpui/app-host/tests/text/main.rs": True,
        "apps/bae-gpui/app-host/tests/title_bar/main.rs": True,
        "apps/bae-gpui/app-host/tests/waits_placeholders/main.rs": True,
        "apps/bae-gpui/app-host/tests/welcome_screen/main.rs": True,
    },
    "apps/bae-gpui/app-test-support": {
        "apps/bae-gpui/app-test-support/src/lib.rs": False,
    },
    "apps/bae-gpui/bae-kit": {
        "apps/bae-gpui/bae-kit/build.rs": False,
        "apps/bae-gpui/bae-kit/src/lib.rs": False,
    },
    "apps/bae-gpui/bae-kit-services": {
        "apps/bae-gpui/bae-kit-services/src/lib.rs": False,
    },
    "apps/bae-gpui/bae-kit-store": {
        "apps/bae-gpui/bae-kit-store/src/lib.rs": False,
    },
    "apps/bae-gpui/bae-kit-views": {
        "apps/bae-gpui/bae-kit-views/src/lib.rs": False,
    },
    "apps/bae-gpui/component-shots": {
        "apps/bae-gpui/component-shots/src/lib.rs": False,
    },
    "apps/bae-gpui/components": {
        "apps/bae-gpui/components/src/lib.rs": False,
    },
    "apps/bae-gpui/document-viewer": {
        "apps/bae-gpui/document-viewer/src/lib.rs": False,
    },
    "apps/bae-gpui/fake-core": {
        "apps/bae-gpui/fake-core/src/lib.rs": False,
    },
    "apps/bae-gpui/fixtures": {
        "apps/bae-gpui/fixtures/src/lib.rs": False,
    },
    "apps/bae-gpui/form-fields": {
        "apps/bae-gpui/form-fields/src/lib.rs": False,
    },
    "apps/bae-gpui/grid-test-support": {
        "apps/bae-gpui/grid-test-support/src/lib.rs": False,
        "apps/bae-gpui/grid-test-support/tests/smoke/main.rs": True,
    },
    "apps/bae-gpui/import-confirmation": {
        "apps/bae-gpui/import-confirmation/src/lib.rs": False,
    },
    "apps/bae-gpui/import-preview": {
        "apps/bae-gpui/import-preview/src/lib.rs": False,
    },
    "apps/bae-gpui/import-window": {
        "apps/bae-gpui/import-window/src/lib.rs": False,
    },
    "apps/bae-gpui/library-browse": {
        "apps/bae-gpui/library-browse/src/lib.rs": False,
    },
    "apps/bae-gpui/library-kit": {
        "apps/bae-gpui/library-kit/src/lib.rs": False,
    },
    "apps/bae-gpui/library-screen": {
        "apps/bae-gpui/library-screen/src/lib.rs": False,
    },
    "apps/bae-gpui/motion": {
        "apps/bae-gpui/motion/src/lib.rs": False,
        "apps/bae-gpui/motion/src/main.rs": False,
    },
    "apps/bae-gpui/now-playing": {
        "apps/bae-gpui/now-playing/src/lib.rs": False,
    },
    "apps/bae-gpui/page-heading": {
        "apps/bae-gpui/page-heading/src/lib.rs": False,
    },
    "apps/bae-gpui/picture-gallery": {
        "apps/bae-gpui/picture-gallery/src/lib.rs": False,
    },
    "apps/bae-gpui/playback-panes": {
        "apps/bae-gpui/playback-panes/src/lib.rs": False,
    },
    "apps/bae-gpui/playlists": {
        "apps/bae-gpui/playlists/src/lib.rs": False,
    },
    "apps/bae-gpui/release-editing": {
        "apps/bae-gpui/release-editing/src/lib.rs": False,
    },
    "apps/bae-gpui/search-signals": {
        "apps/bae-gpui/search-signals/src/lib.rs": False,
    },
    "apps/bae-gpui/services": {
        "apps/bae-gpui/services/build.rs": False,
        "apps/bae-gpui/services/src/lib.rs": False,
    },
    "apps/bae-gpui/settings-window": {
        "apps/bae-gpui/settings-window/src/lib.rs": False,
    },
    "apps/bae-gpui/shot-staging": {
        "apps/bae-gpui/shot-staging/src/lib.rs": False,
    },
    "apps/bae-gpui/shots": {
        "apps/bae-gpui/shots/src/lib.rs": False,
    },
    "apps/bae-gpui/shots-harness": {
        "apps/bae-gpui/shots-harness/src/lib.rs": False,
    },
    "apps/bae-gpui/sort-pills": {
        "apps/bae-gpui/sort-pills/src/lib.rs": False,
    },
    "apps/bae-gpui/storage-cells": {
        "apps/bae-gpui/storage-cells/src/lib.rs": False,
    },
    "apps/bae-gpui/storage-manager": {
        "apps/bae-gpui/storage-manager/src/lib.rs": False,
    },
    "apps/bae-gpui/test-support": {
        "apps/bae-gpui/test-support/src/lib.rs": False,
    },
    "apps/bae-gpui/welcome-screen": {
        "apps/bae-gpui/welcome-screen/src/lib.rs": False,
    },
    "apps/bae-gpui/work-budget-table": {
        "apps/bae-gpui/work-budget-table/src/lib.rs": False,
    },
    "apps/bae-gpui/work-budgets": {
        "apps/bae-gpui/work-budgets/src/lib.rs": False,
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
        "core/bae-import/list/tests/measure.rs": True,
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
    "core/bae-local-discovery": {
        "core/bae-local-discovery/build.rs": False,
        "core/bae-local-discovery/src/lib.rs": False,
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
    "core/bae-networks": {
        "core/bae-networks/build.rs": False,
        "core/bae-networks/src/lib.rs": False,
    },
    "core/bae-own-computer": {
        "core/bae-own-computer/build.rs": False,
        "core/bae-own-computer/src/lib.rs": False,
    },
    "core/bae-pictures": {
        "core/bae-pictures/build.rs": False,
        "core/bae-pictures/src/lib.rs": False,
    },
    "core/bae-playback": {
        "core/bae-playback/build.rs": False,
        "core/bae-playback/src/lib.rs": False,
        "core/bae-playback/tests/measure.rs": True,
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
    "service/bae-storage-worker": {
        "service/bae-storage-worker/src/bin/storage-permit.rs": False,
        "service/bae-storage-worker/src/lib.rs": False,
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
    "core/bae-text": {
        "core/bae-text/src/lib.rs": False,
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
