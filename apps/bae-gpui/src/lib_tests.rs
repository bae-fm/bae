use std::{cell::Cell, io, rc::Rc, sync::mpsc};

use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode, GpuiAppearancePreferences},
    theme::{AccentChoice, SurfaceTone},
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{solid_background, TestAppContext, VisualTestContext, WindowAppearance};

use super::*;
use crate::diagnostics::{BugEvent, CrashCapture};

#[expect(
    clippy::disallowed_methods,
    reason = "the test supplies its own temporary device preferences"
)]
pub(super) fn install_test_appearance(cx: &mut TestAppContext) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        cx.set_global(GpuiAppearancePreferences::open(directory.path()));
    });
    directory
}

/// Sends the operation of each bug reported to it.
pub(super) struct Reports(pub(super) mpsc::Sender<String>);

impl CrashCapture for Reports {
    fn capture(&mut self, event: BugEvent<'_>) {
        self.0.send(event.operation.to_owned()).unwrap();
    }

    fn close(self: Box<Self>) -> io::Result<()> {
        Ok(())
    }
}

/// Runs `input` and holds the work it causes to `budget`.
pub(super) fn counted(
    cx: &TestAppContext,
    counter: &ViewWorkCounter,
    budget: WorkBudget,
    input: impl FnOnce(),
) {
    cx.run_until_parked();
    counter.take();
    input();
    cx.run_until_parked();
    budget.check(&counter.take()).unwrap_or_else(|error| panic!("{error}"));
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
    // No work budget: the test makes no input, and draws the frame it reads.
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
async fn theme_across_windows_updates_once(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    let counter = cx.update(ViewWorkCounter::install);
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        cx.set_global(GpuiAppearancePreferences::open(directory.path()));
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

    std::fs::write(
        directory.path().join("appearance.json"),
        br#"{"mode":"dark","tone":"plum","accent":"mint"}"#,
    )
    .unwrap();
    let updated = GpuiAppearancePreferences::open(directory.path());
    assert_eq!(
        updated.appearance(),
        GpuiAppearance {
            mode: GpuiAppearanceMode::Dark,
            accent: AccentChoice::Mint,
            tone: SurfaceTone::STANDARD,
        }
    );
    let theme = GpuiTheme::resolve(updated.appearance(), WindowAppearance::Light);
    let budget = WorkBudget::discrete("Change the theme across two windows");
    counted(cx, &counter, budget, || cx.update(|cx| cx.set_global(updated)));
    painted_background(first, cx, theme);
    painted_background(second, cx, theme);
    assert_eq!(first_updates.get(), 1);
    assert_eq!(second_updates.get(), 1);
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test supplies its own temporary device preferences"
)]
fn appearance_preferences_default_a_missing_accent() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("appearance.json");
    std::fs::write(&file, br#"{"mode":"light","tone":"plum"}"#).unwrap();
    let preferences = GpuiAppearancePreferences::open(directory.path());
    assert_eq!(preferences.appearance().mode, GpuiAppearanceMode::Light);
    assert_eq!(preferences.appearance().accent, AccentChoice::STANDARD);
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test supplies its own temporary device preferences"
)]
fn appearance_preferences_report_an_unknown_accent() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("appearance.json");
    std::fs::write(&file, br#"{"mode":"light","tone":"plum","accent":"unknown"}"#).unwrap();
    let preferences = GpuiAppearancePreferences::open(directory.path());
    assert_eq!(preferences.appearance(), GpuiAppearance::default());
    let strings = Strings::new(
        LocalePreferences::default().resolve(),
        MessageBugs::new(|detail| panic!("{detail}")),
    );
    let failure = preferences.read_failure(&strings).expect("an unknown accent can't be read");
    let cause = failure.detail.expect("the notice has its cause");
    assert!(cause.contains(file.to_str().unwrap()));
    assert!(cause.contains("Unknown accent \"unknown\""));
}

#[cfg(target_os = "linux")]
#[test]
fn bundled_fonts_shape_arabic_right_to_left() {
    assert_right_to_left_layout("مرحبا", "Noto Sans Arabic");
}

#[cfg(target_os = "linux")]
#[test]
fn bundled_fonts_shape_hebrew_right_to_left() {
    assert_right_to_left_layout("שלום", "Noto Sans Hebrew");
}

/// Text set in the fonts the app bundles, with no system font, which the crate's tests share.
#[cfg(target_os = "linux")]
pub(super) fn bundled_platform() -> &'static std::sync::Arc<gpui_renderer_wgpu::CosmicTextSystem> {
    use std::sync::{Arc, OnceLock};

    use bae_gpui_bae_kit::fonts::{load_bundled_fonts, TEXT_FAMILY};
    use gpui::PlatformTextSystem;
    use gpui_renderer_wgpu::CosmicTextSystem;

    static PLATFORM: OnceLock<Arc<CosmicTextSystem>> = OnceLock::new();
    PLATFORM.get_or_init(|| {
        let platform = Arc::new(CosmicTextSystem::new_without_system_fonts(TEXT_FAMILY));
        assert!(platform.all_font_names().is_empty());
        load_bundled_fonts(platform.as_ref()).unwrap();
        platform
    })
}

#[cfg(target_os = "linux")]
fn assert_right_to_left_layout(text: &str, fallback: &str) {
    use bae_gpui_bae_kit::theme::GpuiThemeTextStyle;
    use gpui::{font, px, PlatformTextSystem, TestDispatcher, TextRun, WindowTextSystem};

    let platform = bundled_platform();
    let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, platform.clone());
    let text_system = WindowTextSystem::new(cx.text_system().clone());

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
    assert!(first.position.x > last.position.x, "{fallback} should lay out {text} from the right");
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

/// A `line` in `language` is laid out in the bundled font `family`, in the direction of the
/// app's words in that language.
#[cfg(target_os = "linux")]
fn desktop_text_direction((language, line, family): (&'static str, &str, &'static str)) {
    use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiThemeTextStyle};
    use gpui::{font, px, PlatformTextSystem, TestDispatcher, TextRun, WindowTextSystem};

    let platform = bundled_platform();
    let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, platform.clone());
    let text_system = WindowTextSystem::new(cx.text_system().clone());
    let style = GpuiThemeTextStyle::BODY;

    let locales =
        LocalePreferences { languages: vec![language.into()], ..Default::default() }.resolve();
    let strings = Strings::new(locales, MessageBugs::new(|message| panic!("{message}")));
    let direction = TextDirection::translated(&strings);
    let isolated = direction.line(line);
    let runs =
        [TextRun { len: isolated.len(), font: style.font_for(language), ..TextRun::default() }];
    let layout = text_system.layout_line(isolated.as_str(), style.size, &runs, None);
    let fallback = platform.font_id(&font(family)).unwrap();
    assert_eq!(direction.is_rtl(), matches!(language, "ar" | "he"));
    assert_eq!(&isolated[3..isolated.len() - 3], line);
    assert!(layout.width > px(0.));
    assert!(layout.runs.iter().any(|run| run.font_id == fallback), "{family} for {line}");
    assert!(layout.runs.iter().flat_map(|run| &run.glyphs).all(|glyph| glyph.id.0 != 0));
}

#[cfg(target_os = "linux")]
bae_gpui_test_support::for_each_case!(desktop_text_direction:
    arabic => ("ar", "مرحبا (FLAC)", "Noto Sans Arabic"),
    hebrew => ("he", "שירים (12)", "Noto Sans Hebrew"),
    simplified_chinese => ("zh-Hans", "音乐", "Noto Sans SC"),
    traditional_chinese => ("zh-Hant", "音樂", "Noto Sans TC"),
    japanese => ("ja", "音楽を再生", "Noto Sans JP"),
    korean => ("ko", "음악 재생", "Noto Sans KR"),
);
