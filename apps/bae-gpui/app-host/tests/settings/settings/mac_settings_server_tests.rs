//! The server each catalog is asked at, which the Import pane has a menu of.

use bae_gpui_bae_kit::BridgeDiscogsTokenStatus;
use bae_gpui_fixtures::settings::import as fixture;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::mac_settings_import_tests::{is_on, open_import, writes_once};
use super::Settings;

fn shows_key_field(settings: &mut Settings) -> bool {
    settings.window.visual.debug_bounds("discogs-key").is_some()
}

#[gpui::test]
async fn picking_a_server_asks_there(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::mirrored_library()).await;
    assert_eq!(settings.chosen("Discogs server"), "bae mirror");
    settings.mark_choice("settings-server-discogs", "down");

    let budget = writes_once("picking_a_server_asks_there");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert_eq!(settings.writes("set_catalog_server"), ["Discogs, Official"]);
    assert_eq!(settings.chosen("Discogs server"), "discogs.com");
    assert_eq!(settings.chosen("MusicBrainz server"), "bae mirror");
    settings.read_aloud();
    assert_eq!(settings.window.focused_aria()["label"], "Discogs key");
    settings.finish();
}

#[gpui::test]
async fn the_key_row_goes_with_the_mirror(_cx: &mut TestAppContext) {
    let mut library = fixture::mirrored_library();
    fixture::pick_discogs_com(&mut library);
    let mut settings = open_import(library).await;
    assert!(shows_key_field(&mut settings));
    settings.mark_choice("settings-server-discogs", "up");

    let budget = writes_once("the_key_row_goes_with_the_mirror");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert_eq!(settings.writes("set_catalog_server"), ["Discogs, Mirror"]);
    assert!(!shows_key_field(&mut settings));
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    settings.finish();
}

#[gpui::test]
async fn a_working_key_shows_in_its_field(_cx: &mut TestAppContext) {
    let mut library = fixture::saved_key(BridgeDiscogsTokenStatus::Valid);
    fixture::add_mirrors(&mut library);
    fixture::pick_discogs_com(&mut library);
    let mut settings = open_import(library).await;
    assert_eq!(settings.node("TextInput", "Discogs key")["aria"]["value"], fixture::SAVED_KEY);
    for words in ["Key saved", "Key not checked", "Invalid key"] {
        assert!(!settings.texts().contains(&words.to_string()), "{words}");
    }
    settings.finish();
}

#[gpui::test]
async fn a_working_key_is_replaced_from_its_field(_cx: &mut TestAppContext) {
    let mut library = fixture::saved_key(BridgeDiscogsTokenStatus::Valid);
    fixture::add_mirrors(&mut library);
    fixture::pick_discogs_com(&mut library);
    let mut settings = open_import(library).await;
    settings.window.click("discogs-key");
    settings.window.shortcut("ctrl-a");
    settings.window.type_text("another-key");
    settings.app.settle().expect("the key is typed");

    let budget = writes_once("a_working_key_is_replaced_from_its_field")
        .allow_draws(4, "the press and release, the check under way, then core's answer");
    settings.interaction(budget, |window| window.click("discogs-key-save"));
    assert_eq!(settings.writes("save_discogs_token"), ["another-key"]);
    assert_eq!(settings.node("TextInput", "Discogs key")["aria"]["value"], "another-key");
    for words in ["Key not checked", "Invalid key", "Checking the key with Discogs…"] {
        assert!(!settings.texts().contains(&words.to_string()), "{words}");
    }
    settings.finish();
}

#[gpui::test]
async fn a_menu_shows_the_pick_being_written(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::mirrored_library()).await;
    settings.mark_choice("settings-server-discogs", "down");
    settings.app.host.line.hold("set_catalog_server");

    let budget = writes_once("a_menu_shows_the_pick_being_written");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert_eq!(settings.chosen("Discogs server"), "discogs.com");

    let budget = WorkBudget::discrete("a_menu_shows_the_pick_being_written")
        .allow_draws(3, "core's answer, and the key's row taking the keyboard");
    settings.app.counted(budget, |app| app.host.line.release("set_catalog_server"));
    assert_eq!(settings.chosen("Discogs server"), "discogs.com");
    settings.finish();
}

#[gpui::test]
async fn a_key_not_checked_is_checked_once_the_pick_is_stored(_cx: &mut TestAppContext) {
    let mut library = fixture::saved_key(BridgeDiscogsTokenStatus::Unvalidated);
    fixture::add_mirrors(&mut library);
    let mut settings = open_import(library).await;
    let asked = settings.writes("revalidate_discogs_token").len();
    settings.mark_choice("settings-server-discogs", "down");
    settings.app.host.line.hold("set_catalog_server");

    let budget = writes_once("a_key_not_checked_is_checked_once_the_pick_is_stored");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert_eq!(settings.writes("revalidate_discogs_token").len(), asked);

    let budget = WorkBudget::discrete("a_key_not_checked_is_checked_once_the_pick_is_stored")
        .allow_draws(4, "core's answer, the key's row, and the check's answer");
    settings.app.counted(budget, |app| app.host.line.release("set_catalog_server"));
    assert_eq!(settings.writes("revalidate_discogs_token").len(), asked + 1);
    settings.finish();
}

#[gpui::test]
async fn a_build_with_no_mirrors_shows_no_mirror(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::synced_library()).await;
    assert!(is_on(&mut settings, "Search MusicBrainz"));
    assert!(is_on(&mut settings, "Search Discogs"));
    settings.read_aloud();
    let labels: Vec<_> = settings
        .window
        .read_aria()
        .into_iter()
        .filter_map(|node| node["label"].as_str().map(str::to_owned))
        .collect();
    assert!(
        !labels.iter().any(|label| label == "MusicBrainz server" || label == "Discogs server"),
        "{labels:?}"
    );
    settings.finish();
}
