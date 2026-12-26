use std::time::Duration;

use bae_gpui_app_host::component_window::{enabled, tab_to};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_settings_window::BuildStamp;
use bae_gpui_work_budgets as budgets;
use gpui::TestAppContext;

use super::Settings;

/// The About pane of a build of one version and revision.
async fn about() -> Settings {
    let build = BuildStamp { version: "1.2.3", revision: Some("0a1b2c3") };
    let mut settings = Settings::open_built(FakeLibrary::new("library-1"), build).await;
    settings.show_page("settings-pane-9");
    settings
}

#[gpui::test]
async fn about_names_the_version_and_offers_no_update_check_in_a_development_build(
    _cx: &mut TestAppContext,
) {
    let mut settings = about().await;

    let texts = settings.texts();
    assert!(texts.contains(&"Version 1.2.3".to_string()), "{texts:?}");
    assert!(texts.contains(&"0a1b2c3".to_string()), "{texts:?}");
    assert!(!enabled(&mut settings.window, "Check for updates…"));
    assert!(texts.contains(&bae_gpui_bae_kit::bridge_discogs_api_notice()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn about_checks_for_updates_by_press_and_keyboard(_cx: &mut TestAppContext) {
    let (mut settings, opened) = Settings::open_updating(FakeLibrary::new("library-1")).await;
    settings.show_page("settings-pane-9");
    assert!(enabled(&mut settings.window, "Check for updates…"));

    settings.interaction(budgets::check_for_updates(), |window| {
        window.click("settings-check-for-updates")
    });
    assert_eq!(opened.borrow().len(), 1);

    settings.window.visual.update(|window, _| window.activate_window());
    tab_to(&mut settings.app, &mut settings.window, "Check for updates…");
    settings.interaction(budgets::check_for_updates(), |window| window.press_space());
    assert_eq!(opened.borrow().len(), 2);
    settings.finish();
}

/// A frame of the logo's motion draws the logo once and leaves the pane and
/// the sidebar as they are.
#[gpui::test]
async fn a_frame_of_the_logo_draws_once(_cx: &mut TestAppContext) {
    let mut settings = about().await;
    let counter = settings.app.cx.update(|cx| {
        cx.set_reduce_motion(false);
        ViewWorkCounter::install(cx)
    });
    settings.window.visual.update(|window, _| window.refresh());
    settings.app.cx.run_until_parked();
    counter.take();

    settings.app.cx.executor().advance_clock(Duration::from_millis(16));
    settings.window.visual.update(|window, cx| window.simulate_next_frame(cx));
    settings.app.cx.run_until_parked();

    let work = counter.take().into_values().collect::<Vec<_>>();
    assert_eq!(work.len(), 1);
    assert_eq!(work[0].draws, 1);
    let renders = |view: &str| {
        let (_, instances) = work[0].renders.iter().find(|(name, _)| name.ends_with(view))?;
        Some(instances.values().sum::<usize>())
    };
    assert_eq!(renders("::FloatingLogo"), Some(1));
    assert_eq!(renders("::GpuiSettingsAbout"), None);
    assert_eq!(renders("::SettingsSidebarView"), None);
    settings.app.cx.update(|cx| cx.set_reduce_motion(true));
    settings.finish();
}
