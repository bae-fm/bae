//! Each catalog's sources in the Import pane, which the person reorders and switches on and off.

use bae_gpui_app_host::component_window::enabled;
use bae_gpui_bae_kit::{
    BridgeCatalogService, BridgeDiscogsTokenStatus, BridgeError, BridgeLookupCatalog,
};
use bae_gpui_fixtures::settings::import as fixture;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{point, px, Modifiers, MouseButton, TestAppContext};

use super::mac_settings_import_tests::{is_on, open_import, writes_once};
use super::Settings;

const MIRROR_FIRST: [&str; 2] = ["bae mirror", "musicbrainz.org"];
const OFFICIAL_FIRST: [&str; 2] = ["musicbrainz.org", "bae mirror"];

/// The names of the MusicBrainz sources as their grips read, top first.
fn order(settings: &mut Settings) -> Vec<String> {
    settings.read_aloud();
    settings
        .window
        .read_aria()
        .into_iter()
        .filter(|node| node["role"] == "Button")
        .filter_map(|node| {
            let label = node["label"].as_str()?;
            let name = label.strip_prefix("Move ")?.strip_suffix(", MusicBrainz")?;
            Some(name.to_owned())
        })
        .collect()
}

fn shows_key_field(settings: &mut Settings) -> bool {
    settings.window.visual.debug_bounds("discogs-key").is_some()
}

#[gpui::test]
async fn dragging_a_source_asks_it_first(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::mirrored_library()).await;
    let middle = |settings: &mut Settings, id: &'static str| {
        settings.window.visual.debug_bounds(id).expect("the pane draws the grip").center()
    };
    let from = middle(&mut settings, "settings-grip-musicbrainz-official");
    let to = middle(&mut settings, "settings-grip-musicbrainz-mirror");

    let budget = WorkBudget::discrete("dragging_a_source_asks_it_first")
        .allow_draws(6, "the press, the drag's start and its line, the drop, and core's answer");
    settings.interaction(budget, |window| {
        let held = Some(MouseButton::Left);
        window.visual.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        window.visual.simulate_mouse_move(from - point(px(0.), px(8.)), held, Modifiers::none());
        window.visual.simulate_mouse_move(to, held, Modifiers::none());
        window.visual.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    });
    assert_eq!(settings.writes("set_metadata_source_first"), ["MusicBrainz, Official"]);
    assert_eq!(order(&mut settings), OFFICIAL_FIRST);
    settings.finish();
}

#[gpui::test]
async fn the_up_arrow_asks_a_source_first(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::mirrored_library()).await;
    settings.window.click("settings-grip-musicbrainz-official");
    settings.app.settle().expect("the grip takes the keyboard");

    let budget = writes_once("the_up_arrow_asks_a_source_first");
    settings.interaction(budget, |window| window.shortcut("up"));
    assert_eq!(settings.writes("set_metadata_source_first"), ["MusicBrainz, Official"]);
    assert_eq!(order(&mut settings), OFFICIAL_FIRST);
    settings.finish();
}

#[gpui::test]
async fn the_move_down_action_asks_the_other_source_first(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::mirrored_library()).await;
    settings.read_aloud();

    let budget = writes_once("the_move_down_action_asks_the_other_source_first");
    settings.interaction(budget, |window| {
        window.screen_reader_click("Button", "Move bae mirror, MusicBrainz")
    });
    assert_eq!(settings.writes("set_metadata_source_first"), ["MusicBrainz, Official"]);
    assert_eq!(order(&mut settings), OFFICIAL_FIRST);
    settings.finish();
}

#[gpui::test]
async fn a_failed_order_write_puts_the_sources_back(_cx: &mut TestAppContext) {
    let mut library = fixture::mirrored_library();
    library.config_edit = Err(BridgeError::config("Test write refusal"));
    let mut settings = open_import(library).await;
    settings.window.click("settings-grip-musicbrainz-official");
    settings.app.settle().expect("the grip takes the keyboard");
    settings.app.host.line.hold("set_metadata_source_first");

    let budget = writes_once("a_failed_order_write_puts_the_sources_back");
    settings.interaction(budget, |window| window.shortcut("up"));
    assert_eq!(order(&mut settings), OFFICIAL_FIRST);

    let budget = writes_once("a_failed_order_write_puts_the_sources_back")
        .allow_draws(4, "the refusal and its alert");
    settings.app.counted(budget, |app| app.host.line.release("set_metadata_source_first"));
    assert_eq!(order(&mut settings), MIRROR_FIRST);
    assert!(settings.window.alert_message().is_some());
    settings.finish();
}

#[gpui::test]
async fn the_last_sources_switch_does_not_move(_cx: &mut TestAppContext) {
    let mut library = fixture::mirrored_library();
    let only = (BridgeLookupCatalog::MusicBrainz, BridgeCatalogService::Mirror);
    fixture::set_sources(&mut library, &[only]);
    let mut settings = open_import(library).await;
    assert!(!enabled(&mut settings.window, "bae mirror, MusicBrainz"));
    assert!(enabled(&mut settings.window, "bae mirror, Discogs"));

    let budget = WorkBudget::discrete("the_last_sources_switch_does_not_move");
    settings.interaction(budget, |window| window.click("settings-source-musicbrainz-mirror"));
    assert!(settings.writes("set_metadata_source_enabled").is_empty());
    assert!(is_on(&mut settings, "bae mirror, MusicBrainz"));
    settings.finish();
}

#[gpui::test]
async fn the_key_field_goes_and_comes_with_discogs_com(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::mirrored_library()).await;
    assert!(shows_key_field(&mut settings));

    let budget = writes_once("the_key_field_goes_and_comes_with_discogs_com");
    settings.interaction(budget, |window| window.click("settings-source-discogs-official"));
    assert!(!shows_key_field(&mut settings));

    let budget = writes_once("the_key_field_goes_and_comes_with_discogs_com");
    settings.interaction(budget, |window| window.click("settings-source-discogs-official"));
    assert!(shows_key_field(&mut settings));
    settings.read_aloud();
    assert_eq!(settings.window.focused_aria()["label"], "API key");
    assert_eq!(
        settings.writes("set_metadata_source_enabled"),
        ["Discogs, Official, false", "Discogs, Official, true"]
    );
    settings.finish();
}

#[gpui::test]
async fn turning_off_discogs_com_with_a_key_asks_first(_cx: &mut TestAppContext) {
    let mut library = fixture::saved_key(BridgeDiscogsTokenStatus::Valid);
    fixture::add_mirrors(&mut library);
    let mut settings = open_import(library).await;

    let budget = WorkBudget::discrete("turning_off_discogs_com_with_a_key_asks_first");
    settings.interaction(budget, |window| window.click("settings-source-discogs-official"));
    settings.node("AlertDialog", "Turn off discogs.com?");
    assert!(settings.writes("set_metadata_source_enabled").is_empty());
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
        !labels.iter().any(|label| label.starts_with("bae mirror") || label.starts_with("Move ")),
        "{labels:?}"
    );
    settings.finish();
}
