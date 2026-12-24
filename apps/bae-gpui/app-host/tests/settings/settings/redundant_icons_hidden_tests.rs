//! A glyph that only repeats a label is not an element of its own to a screen reader.

use bae_gpui_fixtures::settings::import as fixture;
use gpui::TestAppContext;

use super::mac_settings_import_tests::open_import;

#[gpui::test]
async fn info_tip(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::synced_library()).await;
    let button = settings.node("Button", "About MusicBrainz");
    assert!(button["children"].is_null(), "the info tip's glyph is listed: {button}");
    settings.finish();
}
