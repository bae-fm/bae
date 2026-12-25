//! A theme takes the accent, mode and tone the person stores.

use bae_gpui_app_host::settings_directory;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode, GpuiAppearancePreferences},
    theme::{AccentChoice, GpuiTheme, GpuiWindowTheme, SurfaceTone},
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{
    div, px, Context, Entity, InteractiveElement, IntoElement, Render, Rgba, Styled,
    TestAppContext, Window, WindowAppearance,
};
use tempfile::TempDir;

/// A view that fills a box with one color of the theme its window observes.
struct ThemedBox {
    theme: Entity<GpuiWindowTheme>,
    color: fn(GpuiTheme) -> Rgba,
}

impl Render for ThemedBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let color = (self.color)(self.theme.read(cx).theme());
        div().debug_selector(|| "themed".into()).size(px(40.)).bg(color)
    }
}

/// Appearance preferences in a settings folder of their own, which store `stored`, and a window
/// that fills a box with `color` of the theme they give it.
fn themed_box(
    cx: &mut TestAppContext,
    stored: GpuiAppearance,
    color: fn(GpuiTheme) -> Rgba,
) -> (TempDir, HarnessWindow) {
    let settings = settings_directory();
    let preferences = GpuiAppearancePreferences::open(settings.path());
    cx.update(|cx| cx.set_global(preferences));
    store(cx, |appearance| *appearance = stored);
    let handle = cx.add_window(|window, cx| {
        let theme = GpuiWindowTheme::observe(window, cx);
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        ThemedBox { theme, color }
    });
    cx.run_until_parked();
    (settings, HarnessWindow::new(handle.into(), cx))
}

fn store(cx: &mut TestAppContext, change: impl FnOnce(&mut GpuiAppearance)) {
    cx.update_global::<GpuiAppearancePreferences, _>(|preferences, _| {
        preferences.change(change).unwrap();
    });
    cx.run_until_parked();
}

fn assert_the_box_fills(window: &mut HarnessWindow, fill: Rgba) {
    let themed = window.visual.debug_bounds("themed").expect("the window draws the box");
    assert!(window.paints_fill(themed, fill.into()), "the box is not filled with {fill:?}");
}

mod theme_accent_is_the_chosen_accent {
    use super::{assert_a_window_takes_the_accent, AccentChoice, TestAppContext};

    #[gpui::test]
    fn orchid(cx: &mut TestAppContext) {
        assert_a_window_takes_the_accent(cx, AccentChoice::Orchid);
    }

    #[gpui::test]
    fn mint(cx: &mut TestAppContext) {
        assert_a_window_takes_the_accent(cx, AccentChoice::Mint);
    }
}

fn assert_a_window_takes_the_accent(cx: &mut TestAppContext, accent: AccentChoice) {
    let stored = GpuiAppearance { mode: GpuiAppearanceMode::Light, accent, ..Default::default() };
    let (_settings, mut window) = themed_box(cx, stored, GpuiTheme::accent);
    assert_the_box_fills(&mut window, accent.colors().light);
}

mod live_background_tones {
    use super::*;

    #[gpui::test]
    fn reach_an_open_window(cx: &mut TestAppContext) {
        let (_settings, mut window) =
            themed_box(cx, Default::default(), |theme| theme.surfaces().background);
        for (mode, appearance) in [
            (GpuiAppearanceMode::Light, WindowAppearance::Light),
            (GpuiAppearanceMode::Dark, WindowAppearance::Dark),
        ] {
            store(cx, |stored| stored.mode = mode);
            for &tone in SurfaceTone::CHOICES {
                store(cx, |stored| stored.tone = tone);
                assert_the_box_fills(&mut window, tone.surfaces(appearance).background);
            }
        }
    }

    #[test]
    fn resolve_in_each_mode() {
        for (mode, system, appearance) in [
            (GpuiAppearanceMode::Light, WindowAppearance::Dark, WindowAppearance::Light),
            (GpuiAppearanceMode::Dark, WindowAppearance::Light, WindowAppearance::Dark),
        ] {
            for &tone in SurfaceTone::CHOICES {
                let theme =
                    GpuiTheme::resolve(GpuiAppearance { mode, tone, ..Default::default() }, system);
                assert_eq!(theme.surfaces().background, tone.surfaces(appearance).background);
            }
        }
    }
}
