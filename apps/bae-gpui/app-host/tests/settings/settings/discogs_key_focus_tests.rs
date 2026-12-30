//! The Discogs key's field: when it takes the keyboard, and what it does with the typed key.

use bae_gpui_bae_kit::BridgeDiscogsTokenStatus;
use bae_gpui_fixtures::settings::import as fixture;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::mac_settings_import_tests::open_import;

#[gpui::test]
async fn the_key_field_takes_the_keyboard(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::synced_library()).await;
    settings.read_aloud();
    assert_eq!(settings.window.focused_aria()["label"], "API key");
    settings.finish();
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
