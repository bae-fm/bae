//! The app's error alert, over windows that each show it and share one `AppErrorAlert`.

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    theme::{GpuiTheme, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::ErrorAlert;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window, WindowId,
};

use crate::{test_strings::strings_in, FakeApp};

pub(super) const CLOUD: &str = "Could not reach the cloud.";
const POSITION: &str = "Could not save the window position.";
const FOLDER: &str = "The folder is gone.";
const DISK: &str = "The disk is full.";

struct AlertWindow {
    root: FocusHandle,
    stack: Entity<Presentations>,
    _error_alert: Entity<ErrorAlert>,
}

impl Render for AlertWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            focus::window_root(div().size_full().relative().child(self.stack.clone()), &self.root),
            cx,
        )
    }
}

pub(super) struct Opened {
    pub(super) id: WindowId,
    pub(super) window: HarnessWindow,
    /// The window's stack, which shows the error alert.
    pub(super) stack: Entity<Presentations>,
}

impl Opened {
    pub(super) async fn open(app: &FakeApp, alert: &Entity<AppErrorAlert>) -> Self {
        let alert = alert.clone();
        let opening = app.cx.update(|cx| {
            cx.open_window(Default::default(), move |window, cx| {
                cx.new(|cx| {
                    let theme = GpuiTheme::resolve(Default::default(), window.appearance());
                    let theme = GpuiWindowTheme::fixed(theme, cx);
                    let strings = strings_in("en-US").into_entity(cx);
                    let root = cx.focus_handle();
                    let stack = cx.new(|cx| {
                        Presentations::new(root.clone(), theme, strings.clone(), true, window, cx)
                    });
                    let error_alert =
                        cx.new(|cx| ErrorAlert::new(alert, stack.clone(), strings, window, cx));
                    AlertWindow { root, stack, _error_alert: error_alert }
                })
            })
        });
        app.cx.run_until_parked();
        let handle = opening.await.unwrap();
        let mut window = HarnessWindow::new(handle.into(), &app.cx);
        window.set_viewport();
        window.activate_accessibility();
        app.settle().unwrap();
        let stack = app.cx.read(|cx| handle.read(cx).expect("the window is open").stack.clone());
        Self { id: handle.window_id(), window, stack }
    }

    pub(super) fn says(&mut self) -> Option<String> {
        self.window.alert_message()
    }

    fn activate(&mut self, app: &mut FakeApp) {
        app.counted(WorkBudget::discrete("Use another window"), |_| {
            self.window.visual.update(|window, _| window.activate_window())
        });
    }

    /// Press the alert's OK.
    pub(super) fn answer(&mut self, app: &mut FakeApp) {
        let budget = WorkBudget::discrete("Dismiss the error").allow_draws(
            4,
            "GPUI draws the press, the release and the answer, and the window of the next error",
        );
        app.counted(budget, |_| self.window.click("alert-answer-0"));
    }

    fn close(self, app: &mut FakeApp) {
        app.counted(WorkBudget::discrete("Close a window"), |_| self.remove());
    }

    /// Take the window down, which [`FakeApp::finish`] needs done for a window it didn't open.
    pub(super) fn remove(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
    }
}

pub(super) async fn open_app() -> (FakeApp, Entity<AppErrorAlert>) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let alert = app.cx.new(AppErrorAlert::new);
    (app, alert)
}

pub(super) fn report(
    app: &mut FakeApp,
    alert: &Entity<AppErrorAlert>,
    window: WindowId,
    line: &str,
) {
    app.counted(WorkBudget::discrete("Report an error"), |app| {
        let error = DisplayError::new(line.to_owned());
        alert.update(&mut app.cx, |alert, cx| alert.report(window, error, None, cx));
    });
}

#[gpui::test]
async fn errors_follow_one_another(_cx: &mut TestAppContext) {
    let (mut app, alert) = open_app().await;
    let mut main = Opened::open(&app, &alert).await;
    report(&mut app, &alert, main.id, CLOUD);
    report(&mut app, &alert, main.id, POSITION);
    assert_eq!(main.says().as_deref(), Some(CLOUD));
    report(&mut app, &alert, main.id, FOLDER);
    // An error that says what a waiting one says adds nothing.
    report(&mut app, &alert, main.id, POSITION);
    main.answer(&mut app);
    assert_eq!(main.says().as_deref(), Some(POSITION));
    main.answer(&mut app);
    assert_eq!(main.says().as_deref(), Some(FOLDER));
    main.answer(&mut app);
    assert_eq!(main.says(), None);
    main.remove();
    app.finish();
}

#[gpui::test]
async fn an_error_of_a_closed_window_moves(_cx: &mut TestAppContext) {
    let (mut app, alert) = open_app().await;
    let settings = Opened::open(&app, &alert).await;
    let mut main = Opened::open(&app, &alert).await;
    let closed = settings.id;
    report(&mut app, &alert, main.id, CLOUD);
    report(&mut app, &alert, closed, FOLDER);
    assert_eq!(main.says().as_deref(), Some(CLOUD));
    settings.close(&mut app);
    main.answer(&mut app);
    assert_eq!(main.says().as_deref(), Some(FOLDER));
    main.answer(&mut app);
    // One that arrives for a window already closed, with no error ahead of it, moves too.
    report(&mut app, &alert, closed, DISK);
    assert_eq!(main.says().as_deref(), Some(DISK));
    main.answer(&mut app);
    assert_eq!(main.says(), None);
    main.remove();
    app.finish();
}

#[gpui::test]
async fn a_shared_error_shows_only_in_the_front_window(_cx: &mut TestAppContext) {
    let (mut app, alert) = open_app().await;
    let mut back = Opened::open(&app, &alert).await;
    let mut front = Opened::open(&app, &alert).await;
    report(&mut app, &alert, front.id, CLOUD);
    assert_eq!(front.says().as_deref(), Some(CLOUD));
    assert_eq!(back.says(), None);
    report(&mut app, &alert, back.id, POSITION);
    // Once the person dismisses the first error, the second's alert shows in the window it
    // belongs to.
    front.answer(&mut app);
    assert_eq!(front.says(), None);
    assert_eq!(back.says().as_deref(), Some(POSITION));
    back.answer(&mut app);
    assert_eq!(back.says(), None);
    back.remove();
    front.remove();
    app.finish();
}

#[gpui::test]
async fn an_alert_moves_when_its_window_closes(_cx: &mut TestAppContext) {
    let (mut app, alert) = open_app().await;
    let mut used = Opened::open(&app, &alert).await;
    let mut unused = Opened::open(&app, &alert).await;
    let mut shows = Opened::open(&app, &alert).await;
    used.activate(&mut app);
    report(&mut app, &alert, shows.id, CLOUD);
    assert_eq!(shows.says().as_deref(), Some(CLOUD));
    shows.close(&mut app);
    // The window used last takes it, not the one made last.
    assert_eq!(used.says().as_deref(), Some(CLOUD));
    assert_eq!(unused.says(), None);
    used.answer(&mut app);
    assert_eq!(used.says(), None);
    used.remove();
    unused.remove();
    app.finish();
}

#[gpui::test]
async fn an_error_waits_for_a_window(_cx: &mut TestAppContext) {
    let (mut app, alert) = open_app().await;
    let first = Opened::open(&app, &alert).await;
    let closed = first.id;
    first.close(&mut app);
    report(&mut app, &alert, closed, CLOUD);
    let mut next = Opened::open(&app, &alert).await;
    assert_eq!(next.says().as_deref(), Some(CLOUD));
    next.answer(&mut app);
    assert_eq!(next.says(), None);
    next.remove();
    app.finish();
}

#[gpui::test]
async fn an_error_of_a_closed_library_shows(_cx: &mut TestAppContext) {
    let (mut app, alert) = open_app().await;
    let mut main = Opened::open(&app, &alert).await;
    let closed = app.cx.new(|cx| UiStore::new(alert.clone(), cx));
    let _open = app.cx.new(|cx| UiStore::new(alert.clone(), cx));
    app.counted(WorkBudget::discrete("Report an error of the closed library"), |app| {
        let error = DisplayError::new(CLOUD.to_owned());
        closed.update(&mut app.cx, |ui, cx| ui.show_error(main.id, error, None, cx));
    });
    assert_eq!(main.says().as_deref(), Some(CLOUD));
    main.answer(&mut app);
    assert_eq!(main.says(), None);
    main.remove();
    app.finish();
}
