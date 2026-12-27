use std::{
    cell::{Cell, RefCell},
    io,
    rc::Rc,
    sync::mpsc,
};

use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearanceMode, GpuiAppearancePreferences},
    strings::MessageBugs,
    theme::GpuiTheme,
};
use bae_gpui_bae_kit_views::{
    shot_elements::{Paint, ShotPaint},
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    BorrowAppContext, Modifiers, QuitMode, TestAppContext, VisualTestContext, WindowAppearance,
};

use super::*;
use crate::diagnostics::{BugEvent, CrashCapture, Reporter};
use crate::tests::{counted, install_test_appearance};

/// Sends the operation of each bug reported to it.
struct Operations(mpsc::Sender<String>);

impl CrashCapture for Operations {
    fn capture(&mut self, event: BugEvent<'_>) {
        self.0.send(event.operation.to_owned()).unwrap();
    }

    fn close(self: Box<Self>) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_notices_font_failure_reaches_the_crash_reporter() {
    let (sender, reported) = mpsc::channel();
    let reporter = Reporter::new(Some(Box::new(Operations(sender))));
    let loaded = Err(io::Error::other("The font is unreadable"));
    assert!(!notice_fonts_loaded(&reporter, loaded));
    assert_eq!(reported.try_iter().collect::<Vec<_>>(), ["Load bundled fonts"]);
}

#[test]
fn a_notices_causes_cut_a_url_to_its_host() {
    let strings = Strings::new(
        LocalePreferences::default().resolve(),
        MessageBugs::new(|detail| panic!("{detail}")),
    );
    let cause = io::Error::other("Could not reach https://example.com/path?token=secret");
    let notice = NoticeCopy::from_reopen_failure(&strings, ReopenFailure::Window(&cause));
    assert_eq!(notice.cause.as_deref(), Some("Could not reach https://example.com/…"));
}

#[test]
fn launch_notice_names_the_edition_and_explains_uncertain_delivery() {
    let locales =
        LocalePreferences { languages: vec!["pl".into()], ..Default::default() }.resolve();
    let strings = Strings::new(locales, MessageBugs::new(|detail| panic!("{detail}")));
    let edition = NoticeCopy::from_error(&strings, &LaunchError::OtherEdition(Edition::Baeium));
    assert_eq!(edition.title.as_ref(), "Inna edycja jest otwarta");
    assert_eq!(edition.recovery.as_ref(), "Zamknij baeium, a potem ponownie otwórz tę edycję.");
    assert!(edition.cause.is_none());

    let error = LaunchError::Uncertain(io::Error::new(io::ErrorKind::TimedOut, "reply timed out"));
    let uncertain = NoticeCopy::from_error(&strings, &error);
    assert_eq!(uncertain.title.as_ref(), "Nie potwierdzono otwarcia");
    assert_eq!(uncertain.cause.as_deref(), Some("reply timed out"));
    assert_eq!(
        uncertain.recovery.as_ref(),
        "Zanim spróbujesz ponownie, sprawdź, czy okno odtwarzacza pojawiło się na pierwszym planie."
    );
}

#[test]
fn reopen_notice_distinguishes_a_failed_window_from_a_stopped_listener() {
    let strings = Strings::new(
        LocalePreferences::default().resolve(),
        MessageBugs::new(|detail| panic!("{detail}")),
    );
    let cause = io::Error::other("The window could not open");
    let window = NoticeCopy::from_reopen_failure(&strings, ReopenFailure::Window(&cause));
    assert_eq!(window.title.as_ref(), "Could not reopen");
    assert_eq!(window.cause.as_deref(), Some("The window could not open"));

    let cause = io::Error::other("The listener stopped");
    let listener =
        NoticeCopy::from_reopen_failure(&strings, ReopenFailure::ListenerStopped(&cause));
    assert_eq!(listener.title.as_ref(), "Reopening unavailable");
    assert_eq!(listener.recovery.as_ref(), "Quit bae, then open it again.");
    assert_eq!(listener.cause.as_deref(), Some("The listener stopped"));
}

/// Opens a notice as the running app does. The folder keeps the preferences it follows.
async fn open_test_notice(
    cx: &mut TestAppContext,
    dismiss: Option<Dismiss>,
) -> (VisualTestContext, ViewWorkCounter, tempfile::TempDir) {
    let preferences = install_test_appearance(cx);
    let counter = cx.update(ViewWorkCounter::install);
    let locales = LocalePreferences::default().resolve();
    let strings = Strings::new(locales, MessageBugs::new(|detail| panic!("{detail}")));
    let error = LaunchError::Handoff(io::Error::other("Reply timed out"));
    let copy = NoticeCopy::from_error(&strings, &error);
    let window = cx
        .update(|cx| {
            cx.set_quit_mode(QuitMode::Explicit);
            cx.set_reduce_motion(true);
            open_notice(cx, Edition::Bae, copy, GpuiWindowTheme::observe, false, dismiss)
        })
        .await
        .unwrap();
    cx.run_until_parked();
    (VisualTestContext::from_window(window.into(), cx), counter, preferences)
}

fn click(cx: &mut VisualTestContext, counter: &ViewWorkCounter, control: &'static str) {
    counter.take();
    let position = cx.debug_bounds(control).expect("the control is visible").center();
    cx.simulate_click(position, Modifiers::default());
    cx.run_until_parked();
    let counts = counter.take();
    let draws: usize = counts.values().map(|window| window.draws).sum();
    assert!(draws <= 2, "{control}: {counts:?}");
    for work in counts.values() {
        assert!(work.repeated_renders.is_empty(), "{control}: {work:?}");
    }
}

#[gpui::test]
async fn launch_details_reveals_the_causes(cx: &mut TestAppContext) {
    let (mut notice, counter, _preferences) = open_test_notice(cx, None).await;
    assert!(notice.debug_bounds("alert-causes").is_none());
    click(&mut notice, &counter, "launch-details");
    assert!(notice.debug_bounds("alert-causes").is_some());
}

#[gpui::test]
async fn launch_copy_copies_the_causes(cx: &mut TestAppContext) {
    let (mut notice, counter, _preferences) = open_test_notice(cx, None).await;
    click(&mut notice, &counter, "launch-details");
    click(&mut notice, &counter, "alert-copy");
    assert_eq!(
        notice.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("Reply timed out")
    );
}

#[gpui::test]
async fn launch_close_dismisses_the_notice(cx: &mut TestAppContext) {
    let (mut notice, counter, _preferences) = open_test_notice(cx, None).await;
    click(&mut notice, &counter, "launch-close");
    assert!(cx.windows().is_empty());
}

/// A dismissal whose save fails as `results` says, one call after another, and counts its calls.
fn dismissal(results: &'static [bool]) -> (Dismiss, Rc<Cell<usize>>) {
    let calls = Rc::new(Cell::new(0));
    let called = calls.clone();
    let save = move || {
        let saves = results[called.replace(called.get() + 1)];
        saves.then_some(()).ok_or_else(|| io::Error::other("The disk is full").into())
    };
    let dismiss = Dismiss {
        save: Box::new(save),
        not_saved: "The notice was not saved".into(),
        failed: false,
    };
    (dismiss, calls)
}

/// The words the window paints, as a shot records them, with plain spaces where the alert joins
/// words to balance its lines.
fn painted_words(cx: &mut VisualTestContext) -> Vec<String> {
    let words = Rc::new(RefCell::new(Vec::new()));
    let found = words.clone();
    cx.update(|window, cx| {
        cx.set_global(ShotPaint::new(move |paint| {
            if let Paint::Element(element) = paint {
                found.borrow_mut().extend(element.semantics.label);
            }
            None
        }));
        window.refresh();
        window.draw(cx).clear(cx);
        cx.remove_global::<ShotPaint>();
    });
    words.take().into_iter().map(|words: String| words.replace('\u{a0}', " ")).collect()
}

fn says_not_saved(cx: &mut VisualTestContext) -> bool {
    painted_words(cx).iter().any(|words| words.ends_with("The notice was not saved"))
}

#[gpui::test]
async fn launch_close_says_a_dismissal_was_not_saved_and_then_closes(cx: &mut TestAppContext) {
    let (dismiss, saves) = dismissal(&[false, false]);
    let (mut notice, counter, _preferences) = open_test_notice(cx, Some(dismiss)).await;
    click(&mut notice, &counter, "launch-close");
    assert!(says_not_saved(&mut notice), "{:?}", painted_words(&mut notice));
    click(&mut notice, &counter, "launch-details");
    let words = painted_words(&mut notice);
    assert!(words.iter().any(|words| words.contains("The disk is full")), "{words:?}");

    click(&mut notice, &counter, "launch-close");
    assert!(cx.windows().is_empty());
    assert_eq!(saves.get(), 2);
}

#[gpui::test]
async fn closing_the_window_saves_the_dismissal_again(cx: &mut TestAppContext) {
    let (dismiss, saves) = dismissal(&[false, true]);
    let (mut notice, _counter, _preferences) = open_test_notice(cx, Some(dismiss)).await;
    assert!(!notice.simulate_close(), "the notice stays to say that nothing was saved");
    assert!(says_not_saved(&mut notice), "{:?}", painted_words(&mut notice));

    assert!(notice.simulate_close());
    assert_eq!(saves.get(), 2);
}

#[gpui::test]
async fn an_open_notice_follows_a_chosen_appearance(cx: &mut TestAppContext) {
    let (mut notice, counter, _preferences) = open_test_notice(cx, None).await;
    let dark = GpuiAppearance { mode: GpuiAppearanceMode::Dark, ..GpuiAppearance::default() };
    let choosing = cx.clone();
    counted(cx, &counter, WorkBudget::discrete("Choose the dark theme"), || {
        choosing.update(|cx| {
            cx.update_global::<GpuiAppearancePreferences, _>(|preferences, _| {
                preferences.change(|appearance| *appearance = dark).unwrap();
            });
        });
    });
    let background = GpuiTheme::resolve(dark, WindowAppearance::Light).surfaces().background;
    notice.update(|window, _| {
        assert!(window.painted_quads().iter().any(|quad| quad.background == background.into()));
    });
}
