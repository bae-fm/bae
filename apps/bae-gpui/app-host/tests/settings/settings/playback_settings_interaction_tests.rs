use bae_gpui_app_host::component_window::takes_clicks;
use bae_gpui_bae_kit::{
    restore_preference::GpuiRestorePreference, BridgeCastReceiver, BridgeConfig, BridgeError,
    BridgeErrorCategory, BridgeListedCastReceiver, BridgeRendererKind,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::settings::playback as fixture;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use super::Settings;
use crate::FakeApp;

/// A library whose settings `edit` changes from the fake core's.
pub(super) fn library(edit: impl FnOnce(&mut BridgeConfig)) -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    edit(library.config.as_mut().expect("the fixture has settings"));
    library
}

pub(super) fn receiver(playing: bool) -> BridgeListedCastReceiver {
    BridgeListedCastReceiver {
        receiver: BridgeCastReceiver {
            id: "receiver".into(),
            name: "Test Room".into(),
            kind: BridgeRendererKind::Cast,
            model: Some("Test Model".into()),
            address: "192.0.2.27".into(),
            takes_volume: true,
        },
        is_casting: playing,
    }
}

/// The Settings window of `library` on its Playback pane, tall enough to show each section.
pub(super) async fn open_pane(library: FakeLibrary) -> Settings {
    show_pane(Settings::open(library).await)
}

/// Turns `settings` to its Playback pane, tall enough to show each section.
fn show_pane(mut settings: Settings) -> Settings {
    settings.window.resize(size(px(690.), px(900.)));
    settings.app.settle().expect("the window grows");
    settings.window.click("settings-pane-2");
    settings.app.settle().expect("the Playback pane reads");
    settings
}

/// The budget of one press that writes a setting, which the settings read then answers.
fn write_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "the press, the release, the choice and the setting's new value")
}

#[gpui::test]
async fn turning_on_play_on_shows_receivers_and_format(_cx: &mut TestAppContext) {
    let library = library(|_| ());
    library.set_receivers(vec![receiver(false)]);
    let mut settings = open_pane(library).await;
    let texts = settings.texts();
    assert!(!texts.contains(&"Test Room".to_string()), "{texts:?}");

    let budget = write_budget("turning_on_play_on_shows_receivers_and_format");
    settings.interaction(budget, |window| window.click("settings-play-on-other-devices"));

    assert_eq!(settings.writes("set_cast_enabled"), ["true"]);
    let texts = settings.texts();
    for shown in ["Receivers on your network", "Test Room", "Chromecast", "Convert to", "MP3"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
    assert_eq!(settings.node("Switch", "Play on other devices")["aria"]["toggled"], "True");
    settings.finish();
}

#[gpui::test]
async fn enabling_pauses_enables_the_countdown(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|_| ())).await;

    let budget = write_budget("enabling_pauses_enables_the_countdown");
    settings.interaction(budget, |window| window.click("settings-pause-between-sides"));

    assert_eq!(settings.writes("set_pause_between_sides"), ["true"]);
    assert_eq!(settings.node("Switch", "Pause between sides and discs")["aria"]["toggled"], "True");
    let countdown = settings.node("ComboBox", "Resume automatically");
    assert!(takes_clicks(&countdown), "{countdown}");
    settings.finish();
}

#[gpui::test]
async fn changing_countdown_shows_the_new_delay(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|config| config.pause_between_sides = true)).await;
    assert!(settings.texts().contains(&"Never".to_string()));
    settings.window.click("settings-resume-automatically");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks 15 seconds");

    let budget = write_budget("changing_countdown_shows_the_new_delay");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("set_side_pause_countdown"), ["Seconds15"]);
    let texts = settings.texts();
    assert!(texts.contains(&"After 15 seconds".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn enabling_restoration_selects_the_switch(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|_| ())).await;

    let budget = WorkBudget::discrete("enabling_restoration_selects_the_switch");
    settings.interaction(budget, |window| window.click("settings-restore-on-launch"));

    assert_eq!(settings.node("Switch", "Restore on launch")["aria"]["toggled"], "True");
    let saved = GpuiRestorePreference::open(settings.app.preferences_folder());
    assert!(saved.on());
    settings.finish();
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test puts a folder where its own temporary preference file goes"
)]
async fn a_refused_restore_save_keeps_the_switch(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|_| ())).await;
    std::fs::create_dir(settings.app.preferences_folder().join("restore.json"))
        .expect("a folder takes the preference file's place");

    let budget = WorkBudget::discrete("a_refused_restore_save_keeps_the_switch")
        .allow_draws(4, "the press, the release, the alert and its button taking the keys");
    settings.interaction(budget, |window| window.click("settings-restore-on-launch"));

    settings.read_aloud();
    assert_eq!(settings.window.alert_message().as_deref(), Some("Could not save that change."));
    assert_eq!(settings.node("Switch", "Restore on launch")["aria"]["toggled"], "False");
    settings.finish();
}

pub(super) const UNREAD_RESTORE: &str =
    "bae could not read your Restore on launch choice, so it did not \
                              restore playback.";

/// The app after its launch, over a Restore on launch choice it can't read.
#[expect(
    clippy::disallowed_methods,
    reason = "the test writes a bad file over its own temporary preference"
)]
async fn launched_with_an_unread_restore_choice() -> FakeApp {
    let host = FakeBridgeHost::with_library(FakeLibrary::new("library-1"));
    let mut app = FakeApp::open_prepared(host, |folder| {
        std::fs::write(folder.join("restore.json"), "not JSON").expect("a bad preference file");
    })
    .await;
    app.settle().expect("the library opens");
    app.window.activate_accessibility();
    app.settle().expect("the window settles");
    assert_eq!(app.window.alert_message().as_deref(), Some(UNREAD_RESTORE));
    app
}

#[gpui::test]
async fn an_unread_restore_choice_shows_why_until_chosen_again(_cx: &mut TestAppContext) {
    let mut app = launched_with_an_unread_restore_choice().await;
    let calls = app.host.line.calls();
    let opened = calls.iter().find(|call| call.name == "open_library").expect("an open");
    assert_eq!(opened.arguments, "library-1, false");
    app.window.screen_reader_click("Button", "OK");
    app.settle().expect("the alert closes");

    let mut settings = show_pane(Settings::over(app));
    let note = format!("{UNREAD_RESTORE} Turn on Restore on launch to save a new choice.");
    assert!(settings.texts().contains(&note));
    let budget = WorkBudget::discrete("an_unread_restore_choice_shows_why_until_chosen_again");
    settings.interaction(budget, |window| window.click("settings-restore-on-launch"));

    let texts = settings.texts();
    assert!(!texts.contains(&note), "{texts:?}");
    assert_eq!(settings.node("Switch", "Restore on launch")["aria"]["toggled"], "True");
    assert!(GpuiRestorePreference::open(settings.app.preferences_folder()).on());
    settings.finish();
}

#[gpui::test]
async fn the_unread_restore_alert_turns_restore_on(_cx: &mut TestAppContext) {
    let mut app = launched_with_an_unread_restore_choice().await;

    let budget = WorkBudget::discrete("Turn on Restore on launch from the alert");
    app.interaction(budget, |window| {
        window.screen_reader_click("DefaultButton", "Turn on Restore on launch");
    });

    assert_eq!(app.window.alert_message(), None);
    assert!(GpuiRestorePreference::open(app.preferences_folder()).on());
    app.finish();
}

#[gpui::test]
async fn a_library_opens_with_the_saved_restore_choice(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::with_library(FakeLibrary::new("library-1"));
    let app = FakeApp::open_prepared(host, |folder| {
        GpuiRestorePreference::open(folder).set(true).expect("the test saves its own preference");
    })
    .await;
    app.settle().expect("the library opens");

    let calls = app.host.line.calls();
    let opened: Vec<_> = calls.iter().filter(|call| call.name == "open_library").collect();
    assert_eq!(opened.len(), 1, "{opened:?}");
    assert_eq!(opened[0].arguments, "library-1, true");
    app.finish();
}

#[gpui::test]
async fn choosing_per_track_selects_it(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|_| ())).await;
    let label = "Per track bae evens out the volume across tracks for shuffle and playlists.";

    let budget = write_budget("choosing_per_track_selects_it");
    settings.interaction(budget, |window| window.click("settings-loudness-track"));

    assert_eq!(settings.writes("set_loudness"), ["Track"]);
    assert_eq!(settings.node("RadioButton", label)["aria"]["toggled"], "True");
    settings.finish();
}

#[gpui::test]
async fn a_replaced_loudness_write_shows_no_failure(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|_| ())).await;
    settings.app.host.line.hold("set_loudness");
    settings.window.click("settings-loudness-off");
    settings.window.click("settings-loudness-track");
    settings.app.cx.run_until_parked();
    // The first write to return, the replaced one, is refused.
    settings.app.host.libraries[0].refuse_next_settings_write(BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test write refusal".into(),
    });

    settings.app.host.line.release("set_loudness");
    settings.app.settle().expect("both writes return");

    assert_eq!(settings.writes("set_loudness"), ["Off", "Track"]);
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    let label = "Per track bae evens out the volume across tracks for shuffle and playlists.";
    assert_eq!(settings.node("RadioButton", label)["aria"]["toggled"], "True");
    settings.finish();
}

#[gpui::test]
async fn a_refused_loudness_write_shows_why(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|_| ())).await;
    settings.app.host.libraries[0].refuse_next_settings_write(BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test write refusal".into(),
    });

    settings.window.click("settings-loudness-off");
    settings.app.settle().expect("the refused write returns");

    settings.read_aloud();
    assert!(settings.window.alert_message().is_some());
    let label = "Per album bae evens out the volume between albums and keeps the differences between tracks.";
    assert_eq!(settings.node("RadioButton", label)["aria"]["toggled"], "True");
    settings.finish();
}

#[gpui::test]
async fn turning_off_play_on_hides_the_format(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|config| config.cast_enabled = true)).await;
    assert!(settings.texts().contains(&"Convert to".to_string()));

    let budget = write_budget("turning_off_play_on_hides_the_format");
    settings.interaction(budget, |window| window.click("settings-play-on-other-devices"));

    assert_eq!(settings.writes("set_cast_enabled"), ["false"]);
    let texts = settings.texts();
    assert!(!texts.contains(&"Convert to".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn choosing_wav_shows_the_new_format(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|config| config.cast_enabled = true)).await;
    settings.window.click("settings-convert-to");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down");
    settings.app.settle().expect("the menu marks WAV");

    let budget = write_budget("choosing_wav_shows_the_new_format");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("set_cast_transcode_format"), ["Wav"]);
    let texts = settings.texts();
    assert!(texts.contains(&"WAV (lossless)".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn a_receivers_owner_deciding_shows_on_its_row(_cx: &mut TestAppContext) {
    let mut settings = open_pane(fixture::owner_deciding()).await;
    settings.app.host.line.hold("receiver_decision");

    // A receiver that is not playing yet.
    settings.window.click("cast-Kitchen");
    settings.app.cx.run_until_parked();
    // Core takes the cast, then says the receiver's owner decides.
    assert!(settings.app.host.line.hand_on_next(), "core takes the cast");
    settings.app.cx.run_until_parked();

    let texts = settings.texts();
    assert!(texts.contains(&"Accept on Kitchen…".to_string()), "{texts:?}");
    settings.app.host.line.release("receiver_decision");
    settings.app.settle().expect("the receiver answers");
    settings.finish();
}
