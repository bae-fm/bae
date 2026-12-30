//! The Discogs key's field: when it takes the keyboard, and how it follows the Search Discogs
//! switch.

use bae_gpui_app_host::component_window::enabled;
use bae_gpui_bae_kit::{BridgeDiscogsTokenStatus, BridgeSourceAvailability};
use bae_gpui_fixtures::settings::import as fixture;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, TestAppContext};

use super::mac_settings_import_tests::{open_import, KEY_BUTTON_DRAW};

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
    settings.read_aloud();
    assert_ne!(settings.window.focused_aria()["label"], "API key");

    let budget = WorkBudget::discrete("the_key_field_follows_the_search_switch")
        .allow_draws(4, KEY_BUTTON_DRAW);
    settings.interaction(budget, |window| window.click("settings-search-discogs"));
    assert!(enabled(&mut settings.window, "API key"));
    settings.read_aloud();
    assert_eq!(settings.window.focused_aria()["label"], "API key");

    settings.window.type_text("typed-key");
    settings.app.settle().expect("the key is typed");
    assert_eq!(settings.node("TextInput", "API key")["aria"]["value"], "typed-key");
    assert!(rings_the_key_field(&mut settings));

    let budget = WorkBudget::discrete("the_key_field_follows_the_search_switch")
        .allow_draws(4, KEY_BUTTON_DRAW);
    settings.interaction(budget, |window| window.click("settings-search-discogs"));
    assert!(!enabled(&mut settings.window, "API key"));
    assert_ne!(settings.window.focused_aria()["label"], "API key");
    assert_eq!(settings.node("TextInput", "API key")["aria"]["value"], "typed-key");
    assert!(!rings_the_key_field(&mut settings));
    settings.finish();
}

/// Whether the window paints the focus ring, 3 points outside the key's field.
fn rings_the_key_field(settings: &mut super::Settings) -> bool {
    let field = settings.window.visual.debug_bounds("discogs-key").expect("the field shows");
    settings.window.visual.update(|window, _| {
        let ring = field.dilate(px(3.)).scale(window.scale_factor());
        window.painted_quads().iter().any(|quad| quad.bounds == ring)
    })
}

#[gpui::test]
async fn undo_and_redo_reach_the_draft(_cx: &mut TestAppContext) {
    // A refused key shows in the field, which takes the keyboard.
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Rejected)).await;
    settings.read_aloud();
    assert_eq!(settings.window.focused_aria()["label"], "API key");
    let draft = |settings: &mut super::Settings| {
        settings.node("TextInput", "API key")["aria"]["value"].clone()
    };
    assert_eq!(draft(&mut settings), fixture::SAVED_KEY);

    settings.window.shortcut("ctrl-a");
    settings.window.type_text("typed-key");
    settings.app.settle().expect("the key is typed");

    settings.interaction(WorkBudget::discrete("Undo the key"), |window| window.shortcut("ctrl-z"));
    assert_eq!(draft(&mut settings), fixture::SAVED_KEY);
    settings.interaction(WorkBudget::discrete("Redo the key"), |window| {
        window.shortcut("ctrl-shift-z")
    });
    assert_eq!(draft(&mut settings), "typed-key");
    settings.finish();
}
