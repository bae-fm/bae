//! The catalogs' switches in the Import pane: what each writes, and what a refused write shows.

use bae_gpui_bae_kit::{BridgeError, BridgeSourceAvailability};
use bae_gpui_fixtures::settings::import as fixture;
use gpui::TestAppContext;

use super::mac_settings_import_tests::{is_on, open_import, writes_once};

#[gpui::test]
async fn the_write_carries_the_value_it_is_set_to(_cx: &mut TestAppContext) {
    let mut library = fixture::synced_library();
    fixture::set_catalogs(
        &mut library,
        (BridgeSourceAvailability::Off, true),
        (BridgeSourceAvailability::On, true),
    );
    let mut settings = open_import(library).await;

    let budget = writes_once("the_write_carries_the_value_it_is_set_to");
    settings.interaction(budget, |window| window.click("settings-search-musicbrainz"));
    let budget = writes_once("the_write_carries_the_value_it_is_set_to");
    settings.interaction(budget, |window| window.click("settings-search-discogs"));
    assert_eq!(
        settings.writes("set_metadata_source_enabled"),
        ["MusicBrainz, Official, true", "Discogs, Official, false"]
    );
    settings.finish();
}

#[gpui::test]
async fn a_refused_write_is_thrown(_cx: &mut TestAppContext) {
    let mut library = fixture::synced_library();
    let on = (BridgeSourceAvailability::On, true);
    fixture::set_catalogs(&mut library, on, on);
    library.config_edit = Err(BridgeError::config("Test write refusal"));
    let mut settings = open_import(library).await;

    let budget = writes_once("a_refused_write_is_thrown")
        .allow_draws(4, "the press and release, then the refusal and its alert");
    settings.interaction(budget, |window| window.click("settings-search-musicbrainz"));
    settings.read_aloud();
    assert!(settings.window.alert_message().is_some());
    assert!(is_on(&mut settings, "Search MusicBrainz"));
    settings.finish();
}
