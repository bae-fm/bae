use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearanceMode, GpuiAppearancePreferences},
    theme::{AccentChoice, SurfaceTone},
    BridgeError, BridgeErrorCategory,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{playback_settings_interaction_tests::UNREAD_RESTORE, Settings};
use crate::FakeApp;

const UNREAD_APPEARANCE: &str = "bae could not read your saved appearance, so it uses the default.";

/// An appearance file with an accent that bae doesn't offer.
const UNKNOWN_ACCENT: &str = r#"{"mode":"dark","tone":"plum","accent":"unknown"}"#;

/// The app after its launch over an appearance file that holds `contents`, which it can't read,
/// and a Restore on launch file that holds `restore`, if any.
#[expect(
    clippy::disallowed_methods,
    reason = "the test writes bad files over its own temporary preferences"
)]
async fn launched_over(contents: &'static str, restore: Option<&'static str>) -> FakeApp {
    let host = FakeBridgeHost::with_library(FakeLibrary::new("library-1"));
    let mut app = FakeApp::open_prepared(host, |folder| {
        std::fs::write(folder.join("appearance.json"), contents).expect("a bad preference file");
        if let Some(restore) = restore {
            std::fs::write(folder.join("restore.json"), restore).expect("a bad preference file");
        }
    })
    .await;
    app.settle().expect("the library opens");
    app.window.activate_accessibility();
    app.settle().expect("the window settles");
    assert_eq!(app.window.alert_message().as_deref(), Some(UNREAD_APPEARANCE));
    app
}

#[gpui::test]
async fn an_unknown_accent_opens_the_window_and_says_why(_cx: &mut TestAppContext) {
    // No work budget: the test starts the app and makes no input.
    let app = launched_over(UNKNOWN_ACCENT, None).await;
    let cause = app.shown_error_detail().expect("the alert has its cause");
    assert!(cause.contains(r#"Unknown accent "unknown""#), "{cause}");
    app.finish();
}

#[gpui::test]
async fn an_appearance_file_that_is_not_json_opens_the_window_and_says_why(
    _cx: &mut TestAppContext,
) {
    // No work budget: the test starts the app and makes no input.
    let app = launched_over("not JSON", None).await;
    let cause = app.shown_error_detail().expect("the alert has its cause");
    assert!(cause.contains("appearance.json"), "{cause}");
    app.finish();
}

#[gpui::test]
async fn choosing_an_accent_replaces_an_unread_appearance_file(_cx: &mut TestAppContext) {
    let mut app = launched_over(UNKNOWN_ACCENT, None).await;
    app.window.screen_reader_click("DefaultButton", "OK");
    app.settle().expect("the alert closes");
    let mut settings = Settings::over(app);
    let note = format!("{UNREAD_APPEARANCE} Choose a theme, tone or accent to save a new one.");
    assert!(settings.texts().contains(&note));
    assert_eq!(settings.chosen("Theme"), "System");
    assert_eq!(settings.node("RadioButton", "Pink")["aria"]["toggled"], "True");

    let budget = WorkBudget::discrete("choosing_an_accent_replaces_an_unread_appearance_file");
    settings.interaction(budget, |window| window.click("mint"));

    let texts = settings.texts();
    assert!(!texts.contains(&note), "{texts:?}");
    // A file that can't be read opens with Pink.
    assert_eq!(stored(&settings).accent, AccentChoice::Mint);
    settings.finish();
}

#[gpui::test]
async fn unread_appearance_and_restore_files_each_show_an_alert(_cx: &mut TestAppContext) {
    let mut app = launched_over("not JSON", Some("not JSON")).await;

    let budget = WorkBudget::discrete("unread_appearance_and_restore_files_each_show_an_alert");
    app.interaction(budget, |window| window.screen_reader_click("DefaultButton", "OK"));

    assert_eq!(app.window.alert_message().as_deref(), Some(UNREAD_RESTORE));
    app.finish();
}

/// The choices as the computer's preference file keeps them.
fn stored(settings: &Settings) -> bae_gpui_bae_kit::appearance_preferences::GpuiAppearance {
    GpuiAppearancePreferences::open(settings.app.preferences_folder()).appearance()
}

#[gpui::test]
async fn choosing_dark_shows_the_new_theme(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    assert_eq!(settings.chosen("Theme"), "System");
    // Two lines down is Dark.
    settings.mark_choice("settings-theme", "down down");

    let budget = WorkBudget::discrete("choosing_dark_shows_the_new_theme");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert_eq!(settings.chosen("Theme"), "Dark");
    assert_eq!(stored(&settings).mode, GpuiAppearanceMode::Dark);
    settings.finish();
}

#[gpui::test]
async fn choosing_slate_shows_the_new_tone(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    assert_eq!(settings.chosen("Tone"), "Plum");
    let standard = SurfaceTone::CHOICES.iter().position(|tone| *tone == SurfaceTone::STANDARD);
    let slate = SurfaceTone::CHOICES.iter().position(|tone| *tone == SurfaceTone::Slate);
    let (standard, slate) = (standard.unwrap(), slate.unwrap());
    let key = if slate > standard { "down " } else { "up " };

    settings.mark_choice("settings-tone", key.repeat(slate.abs_diff(standard)).trim_end());

    let budget = WorkBudget::discrete("choosing_slate_shows_the_new_tone");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert_eq!(settings.chosen("Tone"), "Slate");
    assert_eq!(stored(&settings).tone, SurfaceTone::Slate);
    settings.finish();
}

#[gpui::test]
async fn clicking_mint_selects_its_swatch(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

    assert_eq!(settings.node("RadioButton", "Pink")["aria"]["toggled"], "True");

    let budget = WorkBudget::discrete("clicking_mint_selects_its_swatch");
    settings.interaction(budget, |window| window.click("mint"));
    assert_eq!(stored(&settings).accent, AccentChoice::Mint);
    assert_eq!(settings.node("RadioButton", "Mint")["aria"]["toggled"], "True");
    assert_eq!(settings.node("RadioButton", "Pink")["aria"]["toggled"], "False");
    settings.finish();
}

#[gpui::test]
async fn clicking_more_shows_the_saved_detail(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

    assert_eq!(settings.node("RadioButton", "Less")["aria"]["toggled"], "True");

    let budget = WorkBudget::discrete("clicking_more_shows_the_saved_detail")
        .allow_draws(3, "The click's press and release, then core's answer");
    settings.interaction(budget, |window| window.click("settings-detail-more"));
    assert_eq!(settings.writes("set_album_head_detail"), ["More"]);
    assert_eq!(settings.node("RadioButton", "More")["aria"]["toggled"], "True");
    settings.finish();
}

#[gpui::test]
async fn refused_detail_restores_the_stored_choice(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.config_edit = Err(BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test write refusal".into(),
    });
    let mut settings = Settings::open(library).await;
    assert_eq!(settings.node("RadioButton", "Less")["aria"]["toggled"], "True");
    settings.app.host.line.hold("set_album_head_detail");

    let budget = WorkBudget::discrete("refused_detail_restores_the_stored_choice")
        .allow_draws(4, "the press, the release, the alert and its button taking the keys");
    let Settings { app, window } = &mut settings;
    app.counted(budget, |app| {
        window.click("settings-detail-more");
        app.cx.run_until_parked();
        let more = window.accessible_node("RadioButton", "More");
        assert_eq!(more["aria"]["toggled"], "True");
        app.host.line.release("set_album_head_detail");
    });

    assert_eq!(settings.node("RadioButton", "Less")["aria"]["toggled"], "True");
    let alert = settings.window.alert_message().expect("the refusal opens an alert");
    assert!(!alert.is_empty());
    settings.finish();
}
