use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearanceMode, GpuiAppearancePreferences},
    theme::{AccentChoice, SurfaceTone},
    BridgeError, BridgeErrorCategory,
};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

/// The choices as the computer's preference file keeps them.
fn stored(settings: &Settings) -> bae_gpui_bae_kit::appearance_preferences::GpuiAppearance {
    GpuiAppearancePreferences::open(settings.preferences.path())
        .expect("the saved preferences can be read")
        .appearance()
}

#[gpui::test]
async fn choosing_dark_shows_the_new_theme(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.window.click("settings-theme");
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut("down down");
    settings.app.settle().expect("the menu marks Dark");

    let budget = WorkBudget::discrete("choosing_dark_shows_the_new_theme");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert!(settings.texts().contains(&"Dark".to_string()));
    assert_eq!(stored(&settings).mode, GpuiAppearanceMode::Dark);
    settings.finish();
}

#[gpui::test]
async fn choosing_slate_shows_the_new_tone(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.window.click("settings-tone");
    settings.app.settle().expect("the menu opens");
    let standard = SurfaceTone::CHOICES.iter().position(|tone| *tone == SurfaceTone::STANDARD);
    let slate = SurfaceTone::CHOICES.iter().position(|tone| *tone == SurfaceTone::Slate);
    let (standard, slate) = (standard.unwrap(), slate.unwrap());
    let key = if slate > standard { "down " } else { "up " };

    settings.window.shortcut(key.repeat(slate.abs_diff(standard)).trim_end());
    settings.app.settle().expect("the menu marks Slate");

    let budget = WorkBudget::discrete("choosing_slate_shows_the_new_tone");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert!(settings.texts().contains(&"Slate".to_string()));
    assert_eq!(stored(&settings).tone, SurfaceTone::Slate);
    settings.finish();
}

#[gpui::test]
async fn clicking_mint_selects_its_swatch(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

    let budget = WorkBudget::discrete("clicking_mint_selects_its_swatch");
    settings.interaction(budget, |window| window.click("mint"));
    assert_eq!(stored(&settings).accent, AccentChoice::Mint);
    assert_eq!(settings.node("RadioButton", "Mint")["aria"]["toggled"], "True");
    settings.finish();
}

#[gpui::test]
async fn clicking_more_shows_the_saved_detail(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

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
    settings.read_aloud();
    settings.app.host.line.hold("set_album_head_detail");
    settings.window.click("settings-detail-more");
    assert_eq!(settings.node_now("RadioButton", "More")["aria"]["toggled"], "True");

    settings.app.host.line.release("set_album_head_detail");
    settings.app.settle().expect("the refused write returns");
    assert_eq!(settings.node("RadioButton", "Less")["aria"]["toggled"], "True");
    let alert = settings.window.alert_message().expect("the refusal opens an alert");
    assert!(!alert.is_empty());
    settings.finish();
}
