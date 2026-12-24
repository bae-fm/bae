//! The Discogs key's field: when it takes the keyboard, and how it follows the Search Discogs
//! switch.

use bae_gpui_app_host::component_window::enabled;
use bae_gpui_bae_kit::BridgeSourceAvailability;
use bae_gpui_fixtures::settings::import as fixture;
use gpui::TestAppContext;

use super::mac_settings_import_tests::{open_import, writes_once};

#[gpui::test]
async fn the_key_field_takes_the_keyboard(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::synced_library()).await;
    settings.read_aloud();
    assert_eq!(settings.window.focused_aria()["label"], "API key");
    settings.finish();
}

#[gpui::test]
async fn the_key_field_follows_the_search_switch(_cx: &mut TestAppContext) {
    let mut library = fixture::synced_library();
    fixture::set_catalogs(
        &mut library,
        (BridgeSourceAvailability::On, false),
        (BridgeSourceAvailability::Off, true),
    );
    let mut settings = open_import(library).await;
    assert!(!enabled(&mut settings.window, "API key"));

    let budget = writes_once("the_key_field_follows_the_search_switch");
    settings.interaction(budget, |window| window.click("settings-search-discogs"));
    assert!(enabled(&mut settings.window, "API key"));
    settings.read_aloud();
    assert_eq!(settings.window.focused_aria()["label"], "API key");

    settings.window.type_text("typed-key");
    settings.app.settle().expect("the key is typed");
    assert_eq!(settings.node("TextInput", "API key")["aria"]["value"], "typed-key");

    let budget = writes_once("the_key_field_follows_the_search_switch");
    settings.interaction(budget, |window| window.click("settings-search-discogs"));
    assert!(!enabled(&mut settings.window, "API key"));
    assert_ne!(settings.window.focused_aria()["label"], "API key");
    assert_eq!(settings.node("TextInput", "API key")["aria"]["value"], "typed-key");
    settings.finish();
}
