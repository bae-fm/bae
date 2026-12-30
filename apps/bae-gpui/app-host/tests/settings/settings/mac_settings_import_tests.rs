//! The Import pane's switches, its import destination and its Discogs key.

use bae_gpui_app_host::component_window::enabled;
use bae_gpui_app_test_support::{HarnessWindow, WindowStep};
use bae_gpui_bae_kit::{
    BridgeDiscogsSaveOutcome, BridgeDiscogsTokenStatus, BridgeError, BridgeErrorCategory,
};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_fixtures::settings::import as fixture;
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{Settings, PANE_LIST};

/// The Settings window over `library` with the Import pane chosen.
pub(super) async fn open_import(library: FakeLibrary) -> Settings {
    let mut settings = Settings::open(library).await;
    settings.window.click("settings-pane-5");
    settings.app.settle().expect("the Import pane opens");
    settings
}

/// Whether the switch `label` is on.
pub(super) fn is_on(settings: &mut Settings, label: &str) -> bool {
    settings.node("Switch", label)["aria"]["toggled"] == "True"
}

/// The budget of a switch or choice whose write core answers.
pub(super) fn writes_once(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(3, "the press and release, then core's answer")
}

/// Why a switch of discogs.com with no key saved draws once more than another switch.
pub(super) const KEY_BUTTON_DRAW: &str =
    "the press and release, core's answer, and the library window's Add Discogs key button";

/// The budget of core's answer to an input, which changes the pane and leaves the pane list
/// alone. A press moves the keyboard, at which GPUI draws every view of the window.
fn core_answers(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(2, "core's answer").allow_renders(
        PANE_LIST,
        0,
        "The answer changes the pane alone",
    )
}

/// [`core_answers`] for an answer that makes Discogs usable: the main window behind the pane then
/// drops its *Add Discogs key…*.
fn a_saved_key_answers(interaction: &'static str) -> WorkBudget {
    core_answers(interaction)
        .allow_draws(3, "core's answer, and the main window behind without Add Discogs key…")
}

/// Clicks the words `text`, as the pointer does.
fn press_words(window: &mut HarnessWindow, text: &'static str) {
    window.visual.update(|window, cx| WindowStep::Press(text).perform(window, cx));
}

/// Holds `call`, clicks `id` within its budget, checks what the screen shows while core has not
/// answered, then hands on the answer within a draw.
fn click_holding(
    settings: &mut Settings,
    interaction: &'static str,
    id: &'static str,
    call: &str,
    while_held: impl FnOnce(&mut Settings),
    answer: fn(&'static str) -> WorkBudget,
) {
    settings.app.host.line.hold(call);
    settings.interaction(writes_once(interaction), |window| window.click(id));
    while_held(settings);
    settings.app.counted(answer(interaction), |app| app.host.line.release(call));
}

#[gpui::test]
async fn saving_a_refused_key_shows_invalid_key(_cx: &mut TestAppContext) {
    let library = fixture::synced_library();
    library.discogs.lock().unwrap().save = BridgeDiscogsSaveOutcome::Rejected;
    let mut settings = open_import(library).await;
    settings.window.type_text("refused-key");
    settings.app.settle().expect("the key is typed");

    click_holding(
        &mut settings,
        "saving_a_refused_key_shows_invalid_key",
        "discogs-key-save",
        "save_discogs_token",
        |settings| {
            assert!(settings.texts().contains(&"Checking the key with Discogs…".to_string()));
            assert!(!enabled(&mut settings.window, "Save"));
        },
        core_answers,
    );
    assert!(settings.texts().contains(&"Invalid key".to_string()));
    assert_eq!(settings.writes("save_discogs_token"), ["refused-key"]);
    settings.finish();
}

#[gpui::test]
async fn saving_a_valid_key_shows_it_was_saved(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::synced_library()).await;
    settings.window.type_text("fixture-key");
    settings.app.settle().expect("the key is typed");

    click_holding(
        &mut settings,
        "saving_a_valid_key_shows_it_was_saved",
        "discogs-key-save",
        "save_discogs_token",
        |settings| {
            assert!(settings.texts().contains(&"Checking the key with Discogs…".to_string()));
            assert!(!enabled(&mut settings.window, "Save"));
        },
        a_saved_key_answers,
    );
    assert!(settings.texts().contains(&"Key saved".to_string()));
    assert_eq!(settings.writes("save_discogs_token"), ["fixture-key"]);
    settings.finish();
}

#[gpui::test]
async fn turning_off_identification_leaves_import_available(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Valid)).await;

    let before = settings.app.host.line.calls().len();

    let budget = writes_once("turning_off_identification_leaves_import_available");
    settings.interaction(budget, |window| window.click("settings-identify"));
    // One write, and no read starts again: the config's open read gives its next value.
    let calls = settings.app.host.line.calls();
    let calls: Vec<_> = calls[before..].iter().map(|call| call.name.as_str()).collect();
    assert_eq!(calls, ["set_identify_automatically", "subscribe_config.next"]);
    assert_eq!(settings.writes("set_identify_automatically"), ["false"]);
    assert!(!is_on(&mut settings, "Identify automatically"));
    assert!(enabled(&mut settings.window, "Import automatically when identified"));
    settings.finish();
}

#[gpui::test]
async fn enabling_automatic_import_does_not_enable_identification(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.config.as_mut().unwrap().identify_automatically = false;
    let mut settings = open_import(library).await;

    let budget = writes_once("enabling_automatic_import_does_not_enable_identification");
    settings.interaction(budget, |window| window.click("settings-import-when-identified"));
    assert_eq!(settings.writes("set_import_when_identified"), ["true"]);
    assert!(is_on(&mut settings, "Import automatically when identified"));
    assert!(!is_on(&mut settings, "Identify automatically"));
    assert!(!settings.texts().contains(&"Import to".to_string()));
    settings.finish();
}

#[gpui::test]
async fn disabling_music_brainz_keeps_discogs_enabled(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Valid)).await;

    let budget = writes_once("disabling_music_brainz_keeps_discogs_enabled");
    settings.interaction(budget, |window| window.click("settings-search-musicbrainz"));
    assert_eq!(settings.writes("set_metadata_source_enabled"), ["MusicBrainz, Official, false"]);
    assert!(!is_on(&mut settings, "Search MusicBrainz"));
    assert!(is_on(&mut settings, "Search Discogs"));
    assert!(!enabled(&mut settings.window, "Search Discogs"));
    settings.finish();
}

#[gpui::test]
async fn disabling_discogs_without_a_key_keeps_music_brainz_enabled(_cx: &mut TestAppContext) {
    let mut settings = open_import(FakeLibrary::new("library-1")).await;

    let budget = WorkBudget::discrete("disabling_discogs_without_a_key_keeps_music_brainz_enabled")
        .allow_draws(4, KEY_BUTTON_DRAW);
    settings.interaction(budget, |window| window.click("settings-search-discogs"));
    assert_eq!(settings.writes("set_metadata_source_enabled"), ["Discogs, Official, false"]);
    assert!(!is_on(&mut settings, "Search Discogs"));
    assert!(is_on(&mut settings, "Search MusicBrainz"));
    assert_eq!(settings.window.alert_message(), None);
    settings.finish();
}

#[gpui::test]
async fn disabling_discogs_with_a_key_asks_first(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Valid)).await;

    let budget = WorkBudget::discrete("disabling_discogs_with_a_key_asks_first");
    settings.interaction(budget, |window| window.click("settings-search-discogs"));
    settings.read_aloud();
    assert_eq!(settings.window.alert_message().as_deref(), Some("bae will delete your saved key."));
    settings.node("AlertDialog", "Turn off Discogs?");
    assert!(settings.writes("set_metadata_source_enabled").is_empty());
    settings.finish();
}

#[gpui::test]
async fn cancelling_turn_off_keeps_discogs_on(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Valid)).await;
    settings.window.click("settings-search-discogs");
    settings.app.settle().expect("the alert opens");

    let budget = WorkBudget::discrete("cancelling_turn_off_keeps_discogs_on");
    settings.interaction(budget, |window| press_words(window, "Cancel"));
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    assert!(settings.writes("set_metadata_source_enabled").is_empty());
    assert!(is_on(&mut settings, "Search Discogs"));
    settings.finish();
}

/// The question stays while another window shows another pane, and its answer still turns
/// Discogs off.
#[gpui::test]
async fn turning_off_after_another_window_selects_a_pane(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Valid)).await;
    settings.window.click("settings-search-discogs");
    settings.app.settle().expect("the alert opens");
    settings.app.select_settings_page(SettingsPage::SaveAs);
    settings.app.settle().expect("the other pane opens");

    let budget = writes_once("turning_off_after_another_window_selects_a_pane");
    settings.interaction(budget, |window| press_words(window, "Turn off"));
    assert_eq!(settings.writes("set_metadata_source_enabled"), ["Discogs, Official, false"]);
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    settings.show_page("settings-pane-5");
    assert!(!is_on(&mut settings, "Search Discogs"));
    settings.finish();
}

/// Tab and a screen reader meet the pane's controls from top to bottom.
#[gpui::test]
async fn the_pane_reads_its_controls_in_order(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Valid)).await;
    settings.read_aloud();
    let controls = settings.window.read_aria().into_iter().filter_map(|node| {
        let role = node["role"].as_str()?;
        if !matches!(role, "Switch" | "Button" | "ComboBox") {
            return None;
        }
        node["label"].as_str().map(str::to_owned)
    });
    let controls: Vec<_> = controls.skip_while(|label| label != "Identify automatically").collect();
    assert_eq!(
        controls,
        [
            "Identify automatically",
            "About MusicBrainz",
            "Search MusicBrainz",
            "About Discogs",
            "Search Discogs",
            "Import automatically when identified",
            "Import to",
        ]
    );
    settings.finish();
}

#[gpui::test]
async fn confirming_discogs_off_clears_the_saved_key(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Valid)).await;
    settings.window.click("settings-search-discogs");
    settings.app.settle().expect("the alert opens");

    let checks = settings.writes("revalidate_discogs_token").len();

    let budget = writes_once("confirming_discogs_off_clears_the_saved_key").allow_draws(
        4,
        "the press and release, core's answer, and the main window behind with Add Discogs key…",
    );
    settings.interaction(budget, |window| press_words(window, "Turn off"));
    assert_eq!(settings.writes("set_metadata_source_enabled"), ["Discogs, Official, false"]);
    // The rows that start to show have no key to check.
    assert_eq!(settings.writes("revalidate_discogs_token").len(), checks);
    assert!(!is_on(&mut settings, "Search Discogs"));
    assert!(!settings.texts().contains(&"Key saved".to_string()));
    settings.finish();
}

#[gpui::test]
async fn checking_the_key_updates_its_status(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::saved_key(BridgeDiscogsTokenStatus::Unvalidated)).await;
    assert!(settings.texts().contains(&"Key not checked".to_string()));
    settings.app.host.libraries[0].discogs.lock().unwrap().recheck =
        Some(BridgeDiscogsTokenStatus::Valid);
    let checks = settings.writes("revalidate_discogs_token").len();

    click_holding(
        &mut settings,
        "checking_the_key_updates_its_status",
        "discogs-check-now",
        "revalidate_discogs_token",
        |settings| {
            assert!(settings.texts().contains(&"Checking the key with Discogs…".to_string()));
        },
        core_answers,
    );
    assert!(settings.texts().contains(&"Key saved".to_string()));
    assert_eq!(settings.writes("revalidate_discogs_token").len(), checks + 1);
    settings.finish();
}

#[gpui::test]
async fn changing_import_destination_shows_this_computer(_cx: &mut TestAppContext) {
    let mut library = fixture::saved_key(BridgeDiscogsTokenStatus::Valid);
    library.config.as_mut().unwrap().import_when_identified = true;
    let mut settings = open_import(library).await;
    assert!(settings.texts().contains(&"Cloud".to_string()));
    settings.window.click("settings-import-destination");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("up");
    settings.app.settle().expect("the menu marks This computer");

    let budget = writes_once("changing_import_destination_shows_this_computer");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert_eq!(settings.writes("set_import_destination"), ["ThisDevice"]);
    assert_eq!(settings.node("ComboBox", "Import to")["aria"]["value"], "This computer");
    settings.finish();
}

#[gpui::test]
async fn disabling_automatic_import_disables_the_destination(_cx: &mut TestAppContext) {
    let mut library = fixture::synced_library();
    library.config.as_mut().unwrap().import_when_identified = true;
    let mut settings = open_import(library).await;
    assert!(enabled(&mut settings.window, "Import to"));

    let budget = writes_once("disabling_automatic_import_disables_the_destination");
    settings.interaction(budget, |window| window.click("settings-import-when-identified"));
    assert_eq!(settings.writes("set_import_when_identified"), ["false"]);
    assert!(!is_on(&mut settings, "Import automatically when identified"));
    assert!(!enabled(&mut settings.window, "Import to"));
    settings.finish();
}

#[gpui::test]
async fn leaving_the_pane_leaves_the_key_saving(_cx: &mut TestAppContext) {
    let library = fixture::synced_library();
    library.discogs.lock().unwrap().save = BridgeDiscogsSaveOutcome::Rejected;
    let mut settings = open_import(library).await;
    settings.window.type_text("refused-key");
    settings.app.settle().expect("the key is typed");
    settings.app.host.line.hold("save_discogs_token");
    settings.window.click("discogs-key-save");
    settings.app.settle().expect("the save is sent");

    let budget = WorkBudget::discrete("leaving_the_pane_leaves_the_key_saving");
    settings.interaction(budget, |window| window.click("settings-pane-0"));
    assert!(settings.texts().contains(&"Theme".to_string()));
    let budget = WorkBudget::discrete("leaving_the_pane_leaves_the_key_saving")
        .allow_draws(2, "Discogs's answer");
    settings.app.counted(budget, |app| app.host.line.release("save_discogs_token"));
    settings.read_aloud();
    assert_eq!(
        settings.window.alert_message().as_deref(),
        Some("Could not save the Discogs key: Invalid key")
    );
    assert_eq!(settings.writes("save_discogs_token"), ["refused-key"]);
    settings.finish();
}

#[gpui::test]
async fn a_saved_key_that_cannot_be_read_offers_retry(_cx: &mut TestAppContext) {
    let library = fixture::saved_key(BridgeDiscogsTokenStatus::Unvalidated);
    library.discogs.lock().unwrap().read_refusal =
        Some(BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The keyring is locked"));
    let mut settings = open_import(library).await;
    let shown = settings.texts();
    assert!(
        shown.iter().any(|text| text.starts_with("Could not read the stored Discogs key")),
        "{shown:?}"
    );

    let budget = writes_once("a_saved_key_that_cannot_be_read_offers_retry")
        .allow_draws(4, "the press and release, the notice's removal, then core's answer");
    settings.interaction(budget, |window| press_words(window, "Retry"));
    assert_eq!(settings.writes("get_discogs_token").len(), 2);
    settings.finish();
}

/// The read of the stored key starts a check, which takes the place of the one
/// Check now started while the read had not answered.
#[gpui::test]
async fn check_now_while_the_key_is_read_ends_its_spinner(_cx: &mut TestAppContext) {
    let library = fixture::saved_key(BridgeDiscogsTokenStatus::Unvalidated);
    let mut settings = Settings::open(library).await;
    settings.app.host.line.hold("get_discogs_token");
    settings.app.host.line.hold("revalidate_discogs_token");
    settings.window.click("settings-pane-5");
    settings.app.settle().expect("the Import pane opens");

    let checks = settings.writes("revalidate_discogs_token").len();
    let interaction = "check_now_while_the_key_is_read_ends_its_spinner";
    settings.interaction(writes_once(interaction), |window| window.click("discogs-check-now"));
    assert_eq!(settings.writes("revalidate_discogs_token").len(), checks + 1);

    settings
        .app
        .counted(core_answers(interaction), |app| app.host.line.release("get_discogs_token"));
    // The read's check takes the place of the one Check now started.
    assert_eq!(settings.writes("revalidate_discogs_token").len(), checks + 2);
    settings.app.counted(core_answers(interaction), |app| {
        app.host.line.release("revalidate_discogs_token")
    });

    assert!(!settings.texts().contains(&"Checking the key with Discogs…".to_string()));
    assert!(enabled(&mut settings.window, "Check now"));
    settings.finish();
}

/// The board of the pane with no key: Search Discogs is on and its field is empty.
#[gpui::test]
async fn a_library_with_no_key_shows_the_empty_field(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::synced_library()).await;
    assert!(is_on(&mut settings, "Search Discogs"));
    assert!(enabled(&mut settings.window, "API key"));
    assert!(!enabled(&mut settings.window, "Save"));
    let field = settings
        .window
        .painted_semantics()
        .into_iter()
        .find(|(semantics, _)| semantics.label.as_deref() == Some("API key"))
        .expect("the pane paints the key's field");
    assert_eq!(field.0.placeholder.as_deref(), Some("Your free Discogs key"));
    settings.finish();
}
