use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode, GpuiAppearancePreferences},
    theme::{AccentChoice, SurfaceTone},
};
use gpui::{solid_background, TestAppContext, VisualTestContext, WindowAppearance};

use super::*;

#[expect(
    clippy::disallowed_methods,
    reason = "the test supplies its own temporary device preferences"
)]
pub(super) fn install_test_appearance(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        cx.set_global(GpuiAppearancePreferences::open(directory.path().to_owned()).unwrap());
    });
}

fn painted_background(window: WindowHandle<RootView>, cx: &mut TestAppContext, theme: GpuiTheme) {
    let mut view = VisualTestContext::from_window(window.into(), cx);
    view.update(|window, cx| {
        window.draw(cx).clear(cx);
        let expected = solid_background(theme.surfaces().background);
        assert!(window.painted_quads().iter().any(|quad| quad.background == expected));
    });
}

#[gpui::test]
async fn fixed_appearance_draws_the_themed_background(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let appearance = GpuiAppearance { mode: GpuiAppearanceMode::Dark, ..GpuiAppearance::default() };
    let theme = GpuiTheme::resolve(appearance, WindowAppearance::Light);
    let window = cx
        .update(|cx| {
            open_fixed_window(
                theme,
                cx,
                || Ok(LocalePreferences::default()),
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        })
        .await
        .unwrap();
    painted_background(window, cx, theme);
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test supplies its own temporary device preferences"
)]
async fn theme_across_windows_updates_once_and_persists(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        cx.set_global(GpuiAppearancePreferences::open(directory.path().to_owned()).unwrap());
    });
    let open = |cx: &mut App| {
        open_window_with_locales(
            cx,
            || Ok(LocalePreferences::default()),
            MessageBugs::new(|detail| panic!("{detail}")),
        )
    };
    let first = cx.update(open).await.unwrap();
    let second = cx.update(open).await.unwrap();

    let observe = |window: WindowHandle<RootView>| {
        let notifications = Rc::new(Cell::new(0));
        let count = notifications.clone();
        let subscription = cx.update(|cx| {
            let root = window.root(cx).unwrap();
            let theme = root.read(cx).theme.clone();
            cx.observe(&theme, move |_, _| count.set(count.get() + 1))
        });
        (notifications, subscription)
    };
    let (first_updates, _first_observer) = observe(first);
    let (second_updates, _second_observer) = observe(second);

    let appearance = GpuiAppearance {
        mode: GpuiAppearanceMode::Dark,
        accent: AccentChoice::Mint,
        tone: SurfaceTone::STANDARD,
    };
    let theme = GpuiTheme::resolve(appearance, WindowAppearance::Light);
    cx.update(|cx| GpuiAppearancePreferences::save(appearance, cx)).unwrap();
    painted_background(first, cx, theme);
    painted_background(second, cx, theme);
    assert_eq!(first_updates.get(), 1);
    assert_eq!(second_updates.get(), 1);
    assert_eq!(
        GpuiAppearancePreferences::open(directory.path().to_owned()).unwrap().appearance(),
        appearance,
    );
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test supplies its own temporary device preferences"
)]
fn theme_across_windows_defaults_missing_accent_and_keeps_choices_when_save_fails(
    cx: &mut TestAppContext,
) {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("appearance.json");
    std::fs::write(&file, br#"{"mode":"light","tone":"plum"}"#).unwrap();
    let preferences = GpuiAppearancePreferences::open(directory.path().to_owned()).unwrap();
    let prior = preferences.appearance();
    assert_eq!(prior.mode, GpuiAppearanceMode::Light);
    assert_eq!(prior.accent, AccentChoice::STANDARD);

    std::fs::rename(&file, directory.path().join("prior.json")).unwrap();
    std::fs::create_dir(&file).unwrap();
    cx.update(|cx| {
        cx.set_global(preferences);
        assert!(GpuiAppearancePreferences::save(GpuiAppearance::default(), cx).is_err());
        assert_eq!(cx.global::<GpuiAppearancePreferences>().appearance(), prior);
    });
}

#[cfg(target_os = "linux")]
#[test]
fn bundled_fonts_shape_right_to_left_text() {
    use std::sync::Arc;

    use bae_gpui_bae_kit::fonts::{load_bundled_fonts, TEXT_FAMILY};
    use gpui::{font, px, PlatformTextSystem, TestDispatcher, TextRun, WindowTextSystem};
    use gpui_renderer_wgpu::CosmicTextSystem;

    let platform = Arc::new(CosmicTextSystem::new_without_system_fonts(TEXT_FAMILY));
    assert!(platform.all_font_names().is_empty());
    load_bundled_fonts(platform.as_ref()).unwrap();
    let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, platform.clone());
    let text_system = WindowTextSystem::new(cx.text_system().clone());

    for (text, fallback) in [("مرحبا", "Noto Sans Arabic"), ("שלום", "Noto Sans Hebrew")] {
        let style = GpuiThemeTextStyle::BODY;
        let run = TextRun { len: text.len(), font: style.font(), ..TextRun::default() };
        let layout = text_system.layout_line(text, style.size, &[run], None);
        let fallback_id = platform.font_id(&font(fallback)).unwrap();
        assert!(layout.width > px(0.));
        assert_eq!(layout.runs.len(), 1);
        let run = &layout.runs[0];
        assert_eq!(run.font_id, fallback_id);
        assert!(run.glyphs.iter().all(|glyph| glyph.id.0 != 0));
        let first = run.glyphs.iter().min_by_key(|glyph| glyph.index).unwrap();
        let last = run.glyphs.iter().max_by_key(|glyph| glyph.index).unwrap();
        assert!(
            first.position.x > last.position.x,
            "{fallback} should lay out {text} from the right"
        );
    }
}

#[test]
fn system_appearance_resolves_vibrant_variants_and_respects_light() {
    let system = GpuiAppearance::default();
    let light = GpuiAppearance { mode: GpuiAppearanceMode::Light, ..system };
    let dark = GpuiTheme::resolve(system, WindowAppearance::Dark);
    let aqua = GpuiTheme::resolve(system, WindowAppearance::Light);
    assert_ne!(dark, aqua);
    assert_eq!(GpuiTheme::resolve(system, WindowAppearance::VibrantDark), dark);
    assert_eq!(GpuiTheme::resolve(system, WindowAppearance::VibrantLight), aqua);
    assert_eq!(GpuiTheme::resolve(light, WindowAppearance::Dark), aqua);
}
