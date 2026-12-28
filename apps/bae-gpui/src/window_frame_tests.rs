use std::time::Duration;

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiSpinner};
use gpui::{
    bounds, div, point, px, size, AppContext, Context, IntoElement, ParentElement, Render,
    TestAppContext, Window, WindowAppearance, WindowOptions, WindowVisibility,
};

use super::{
    placement::{Anchor, Display, SavedFrame},
    preferences::FramePreferences,
    CompanionWindow,
};

fn rect(x: f32, y: f32, width: f32, height: f32) -> gpui::Bounds<gpui::Pixels> {
    bounds(point(px(x), px(y)), size(px(width), px(height)))
}

fn display(key: &str, area: gpui::Bounds<gpui::Pixels>) -> Display {
    Display { key: Some(key.into()), area, usable: area, gpui_id: None, primary: false }
}

fn settings(width: f32, height: f32) -> CompanionWindow {
    CompanionWindow::Settings { content_size: size(px(width), px(height)) }
}

/// Where the person moved a Settings window on the left of two displays.
fn moved() -> gpui::Bounds<gpui::Pixels> {
    rect(-1500., 220., 500., 320.)
}

/// The two displays, and the frame saved for the window at [`moved`].
fn saved_on_the_left_display() -> ([Display; 2], SavedFrame) {
    let left = display("left", rect(-1600., 100., 1600., 1000.));
    let right = display("right", rect(0., 0., 1400., 900.));
    let saved = settings(500., 320.).sample(moved(), Some(&left), false).unwrap().unwrap();
    ([left, right], saved)
}

mod desktop_restore_and_deferred_quit_restores_moved_window {
    use super::*;

    #[test]
    fn at_the_same_size() {
        let (displays, saved) = saved_on_the_left_display();
        let restored =
            settings(500., 320.).restore(Some(&saved), &displays, displays.last(), false);
        assert_eq!(restored.0, moved());
    }

    #[test]
    fn at_a_larger_size() {
        let (displays, saved) = saved_on_the_left_display();
        let restored =
            settings(570., 380.).restore(Some(&saved), &displays, displays.last(), false);
        assert_eq!(restored.0, rect(-1500., 220., 570., 380.));
    }

    #[test]
    fn whose_display_is_gone() {
        let (displays, saved) = saved_on_the_left_display();
        let remaining = &displays[1..];
        let restored =
            settings(500., 320.).restore(Some(&saved), remaining, displays.last(), false);
        assert_eq!(restored.0, rect(450., 290., 500., 320.));
    }

    #[test]
    fn on_a_display_scaled_since() {
        let (_, saved) = saved_on_the_left_display();
        let scaled = display("left", rect(-800., 50., 800., 500.));
        let restored = settings(570., 380.).restore(Some(&saved), &[scaled], None, false);
        assert_eq!(restored.0, rect(-700., 170., 570., 380.));
    }
}

/// A scaled display's edges are fractions, so a window's place on it rounds.
#[test]
fn desktop_restore_and_deferred_quit_restores_a_window_as_wide_as_a_scaled_display() {
    let area = rect(1280. / 1.5, 0., 1920. / 1.5, 1080. / 1.5);
    let scaled = display("scaled", area);
    let role = CompanionWindow::StorageManager;
    let saved = role.sample(area, Some(&scaled), false).unwrap().unwrap();

    assert_eq!(role.restore(Some(&saved), &[scaled], None, false).0, area);
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test uses a temporary device preferences directory"
)]
fn desktop_restore_and_deferred_quit_reports_an_unidentified_display_without_losing_the_saved_frame(
) {
    let dir = tempfile::tempdir().unwrap();
    let role = CompanionWindow::StorageManager;
    let mut preferences = FramePreferences::open(dir.path(), role, false).0;
    let known = display("left", rect(-1600., 0., 1600., 1000.));
    let saved = role.sample(rect(-1500., 25., 1100., 660.), Some(&known), false).unwrap().unwrap();
    preferences.save(saved.clone()).unwrap();
    let unknown = Display { key: None, ..known };
    assert!(role.sample(rect(-1460., 25., 1100., 660.), Some(&unknown), false).is_err());
    assert_eq!(preferences.saved(), Some(&saved));
    assert_eq!(FramePreferences::open(dir.path(), role, false).0.saved(), Some(&saved));
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test injects a write failure in a temporary device preferences directory"
)]
fn desktop_restore_and_deferred_quit_preserves_the_saved_frame_on_write_failure() {
    let dir = tempfile::tempdir().unwrap();
    let role = CompanionWindow::StorageManager;
    let (mut preferences, error) = FramePreferences::open(dir.path(), role, false);
    assert!(error.is_none());
    let first = SavedFrame::Storage {
        anchor: Some(Anchor { display: "display".into(), offset: point(px(5.), px(12.)) }),
        size: size(px(700.), px(600.)),
    };
    preferences.save(first.clone()).unwrap();
    assert!(!preferences.save(first.clone()).unwrap());
    let path = dir.path().join("storage-window.json");
    std::fs::rename(&path, dir.path().join("saved.json")).unwrap();
    std::fs::create_dir(&path).unwrap();
    let next = SavedFrame::Storage { anchor: None, size: size(px(800.), px(600.)) };
    assert!(preferences.save(next).is_err());
    assert_eq!(preferences.saved(), Some(&first));
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(dir.path().join("saved.json"), &path).unwrap();
    assert_eq!(FramePreferences::open(dir.path(), role, false).0.saved(), Some(&first));
}

#[test]
fn desktop_restore_and_deferred_quit_wayland_keeps_size_without_coordinates() {
    let role = CompanionWindow::StorageManager;
    let moved = rect(-500., 200., 900., 500.);
    let saved = role.sample(moved, None, true).unwrap();
    assert_eq!(saved, Some(SavedFrame::Storage { anchor: None, size: moved.size }),);
    assert_eq!(role.restore(saved.as_ref(), &[], None, true).0, rect(0., 0., 900., 500.),);
    assert!(role.sample(rect(0., 0., 0., 500.), None, true).is_err());
    assert!(role.sample(rect(0., 0., f32::INFINITY, 500.), None, true).is_err());
}

#[test]
fn desktop_restore_and_deferred_quit_selects_one_output_on_an_x11_screen() {
    let mut left = display("left", rect(0., 0., 1280., 900.));
    let mut right = display("right", rect(1280., 0., 1600., 900.));
    let screen = Some(gpui::DisplayId::new(0));
    left.gpui_id = screen;
    right.gpui_id = screen;
    right.usable = rect(1280., 25., 1600., 875.);
    let outputs = [left, right];
    let frame = rect(1200., 0., 800., 650.);
    let display = Display::most_overlapped(&outputs, frame).unwrap();
    assert_eq!(display.key.as_deref(), Some("right"));
    let role = CompanionWindow::StorageManager;
    let saved = role.sample(frame, Some(display), false).unwrap().unwrap();
    assert_eq!(
        role.restore(Some(&saved), &outputs, None, false),
        (rect(1280., 25., 800., 650.), screen),
    );
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test uses a temporary device preferences directory"
)]
fn desktop_restore_and_deferred_quit_writes_settled_normal_bounds(cx: &mut gpui::TestAppContext) {
    use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};

    use super::{CompanionPlacement, SETTLE};

    // No work budget: the window shows no view of the app's, and the test reads
    // what the frame saver writes.
    let dir = tempfile::tempdir().unwrap();
    let role = CompanionWindow::StorageManager;
    let clock = cx.executor().clone();
    let visible = cx.add_empty_window();
    let autosave = visible.update(|window, cx| {
        let strings = Strings::new(
            LocalePreferences::default().resolve(),
            MessageBugs::new(|message| panic!("{message}")),
        );
        let (_, placement, warnings) =
            CompanionPlacement::prepare(role, dir.path(), None, &strings, cx).unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        placement.observe(window, cx, |error, _, _| panic!("{error}"))
    });
    let saved = || FramePreferences::open(dir.path(), role, false).0;
    visible.simulate_resize(size(px(810.), px(600.)));
    visible.simulate_resize(size(px(820.), px(600.)));
    assert!(saved().saved().is_none());
    clock.advance_clock(SETTLE);
    clock.run_until_parked();
    let normal = saved().saved().unwrap().clone();
    assert!(matches!(normal, SavedFrame::Storage { size, .. } if size.width == px(820.)));

    let handle = visible.update(|window, _| window.window_handle());
    cx.simulate_window_visibility_change(handle, WindowVisibility::Hidden);
    cx.simulate_window_resize(handle, size(px(500.), px(320.)));
    clock.run_until_parked();
    clock.advance_clock(SETTLE);
    clock.run_until_parked();
    assert_eq!(saved().saved(), Some(&normal));
    handle
        .update(cx, |_, window, cx| {
            autosave.update(cx, |autosave, cx| autosave.flush(window, cx)).unwrap();
            window.remove_window();
        })
        .unwrap();
    assert_eq!(saved().saved(), Some(&normal));
}

/// A window that shows a spinner and nothing else.
struct SpinnerWindow;

impl Render for SpinnerWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        ViewWorkCounter::root(div().child(GpuiSpinner::unread(theme)), cx)
    }
}

#[gpui::test]
async fn a_spinner_turns_once_its_window_is_shown(cx: &mut TestAppContext) {
    // With reduced motion the spinner draws its view again at each step, which this counts.
    let counter = cx.update(|cx| {
        cx.set_reduce_motion(true);
        ViewWorkCounter::install(cx)
    });
    let window = cx
        .update(|cx| super::open(cx, WindowOptions::default(), |_, cx| cx.new(|_| SpinnerWindow)))
        .await
        .unwrap();
    // X11 hides a new window until it maps it, which is after GPUI first draws it. The test
    // platform opens every window shown, so this hides the window and draws it again.
    cx.simulate_window_visibility_change(window.into(), WindowVisibility::Hidden);
    window.update(cx, |_, window, _| window.refresh()).unwrap();
    cx.run_until_parked();
    let draws_after = |cx: &mut TestAppContext, elapsed| {
        counter.take();
        cx.executor().advance_clock(elapsed);
        cx.run_until_parked();
        counter.take().get(&window.window_id()).map_or(0, |work| work.draws)
    };
    let step = Duration::from_millis(300);
    assert_eq!(draws_after(cx, step), 0);

    counter.take();
    cx.simulate_window_visibility_change(window.into(), WindowVisibility::Visible);
    cx.run_until_parked();
    assert_eq!(counter.take()[&window.window_id()].draws, 1);
    assert_eq!(draws_after(cx, step), 1);
}
