mod error_order;
mod layers;
mod menu_buttons;
mod menus;
mod stage;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, focus, view_work_counter::ViewWorkCounter, AlertButtonRole, GpuiAlert,
    GpuiAlertButton, GpuiErrorDetails,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, size, AppContext, Bounds, Context, FocusHandle, IntoElement, ParentElement,
    Render, SharedString, Styled, TestAppContext, Window, WindowHandle,
};

use crate::FakeApp;

const MESSAGE: &str = "Something went wrong.";

/// A message longer than the alert shows at once.
fn long_message() -> String {
    (1..=60).map(|line| format!("Row {line} failed.")).collect::<Vec<_>>().join("\n")
}

struct AlertFixture {
    root: FocusHandle,
    first: FocusHandle,
    cancel: FocusHandle,
    role: AlertButtonRole,
    label: &'static str,
    message: SharedString,
    causes: Option<SharedString>,
    copy: FocusHandle,
    answers: Vec<&'static str>,
}

impl Render for AlertFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let answer = cx.listener(|fixture, _: &(), _, _| fixture.answers.push("answer"));
        let cancel = cx.listener(|fixture, _: &(), _, _| fixture.answers.push("cancel"));
        let alert = GpuiAlert {
            theme: GpuiTheme::resolve(Default::default(), window.appearance()),
            title: "Error".into(),
            message: Some(self.message.clone()),
            spinner: false,
            details: self.causes.clone().map(|causes| {
                let direction = TextDirection::LeftToRight;
                GpuiErrorDetails::new(
                    causes,
                    None,
                    "Copy details".into(),
                    self.copy.clone(),
                    direction,
                )
            }),
            suppression: None,
            actions: vec![
                GpuiAlertButton::new(
                    Control::new("test-answer", self.label, &self.first),
                    self.role,
                    move |window, cx| answer(&(), window, cx),
                ),
                GpuiAlertButton::new(
                    Control::new("test-cancel", "Cancel", &self.cancel),
                    AlertButtonRole::Cancel,
                    move |window, cx| cancel(&(), window, cx),
                ),
            ],
            bundled_fonts: true,
            dimmed: false,
        };
        ViewWorkCounter::root(
            focus::window_root(div().size_full().relative().child(alert), &self.root),
            cx,
        )
    }
}

async fn open_alert(
    app: &FakeApp,
    role: AlertButtonRole,
    label: &'static str,
    message: impl Into<SharedString>,
) -> (WindowHandle<AlertFixture>, HarnessWindow, ViewWorkCounter) {
    let message = message.into();
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), move |window, cx| {
            cx.new(|cx| {
                let first = cx.focus_handle();
                window.focus(&first, cx);
                AlertFixture {
                    root: cx.focus_handle(),
                    first,
                    cancel: cx.focus_handle(),
                    role,
                    label,
                    message,
                    causes: None,
                    copy: cx.focus_handle(),
                    answers: Vec::new(),
                }
            })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let handle = opening.await.unwrap();
    let mut window = HarnessWindow::new(handle.into(), &app.cx);
    window.set_viewport();
    app.settle().unwrap();
    counter.take();
    (handle, window, counter)
}

#[gpui::test]
async fn the_alert_holds_its_words(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (handle, mut window, counter) =
        open_alert(&app, AlertButtonRole::Action, "OK", MESSAGE).await;
    let panel = window.visual.debug_bounds("alert").unwrap();
    let ok = window.visual.debug_bounds("test-answer").unwrap();
    let cancel = window.visual.debug_bounds("test-cancel").unwrap();
    assert!(panel.contains(&ok.center()));
    assert!(ok.center().x > cancel.center().x);

    window.shortcut("enter");
    app.settle().unwrap();
    WorkBudget::discrete("Accept the alert").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| handle.read(cx).unwrap().answers.clone()), ["answer"]);

    window.activate_accessibility();
    app.settle().unwrap();
    WorkBudget::discrete("Activate the accessibility tree")
        .allow_draws(1, "GPUI exposes the visible alert to the reader")
        .check(&counter.take())
        .unwrap();
    let tree = window.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    assert!(
        nodes.values().any(|node| {
            node["aria"]["role"] == "AlertDialog"
                && node["aria"]["label"] == "Error"
                && node["aria"]["description"] == "Something went wrong."
        }),
        "{tree}"
    );
    window.click_accessible("DefaultButton", "OK", "test-answer");
    app.settle().unwrap();
    WorkBudget::discrete("Press the accessible alert action").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| handle.read(cx).unwrap().answers.clone()), ["answer", "answer"]);
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn destructive_default_does_not_answer_on_return(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (handle, mut window, counter) =
        open_alert(&app, AlertButtonRole::Destructive, "Remove from this computer", MESSAGE).await;
    let first = window.visual.debug_bounds("test-answer").unwrap();
    let cancel = window.visual.debug_bounds("test-cancel").unwrap();
    assert_eq!(first.size.width, cancel.size.width);
    assert!(first.center().y < cancel.center().y);

    window.shortcut("enter");
    app.settle().unwrap();
    WorkBudget::discrete("Press Return with a destructive first action")
        .check(&counter.take())
        .unwrap();
    assert!(app.cx.read(|cx| handle.read(cx).unwrap().answers.is_empty()));

    window.shortcut("escape");
    app.settle().unwrap();
    WorkBudget::discrete("Cancel the alert").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| handle.read(cx).unwrap().answers.clone()), ["cancel"]);
    app.settle().unwrap();
    assert!(counter.take().is_empty());
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn a_long_message_keeps_the_buttons_on_screen(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (_, mut window, counter) =
        open_alert(&app, AlertButtonRole::Action, "OK", long_message()).await;
    let shown = window
        .visual
        .update(|window, _| Bounds { origin: point(px(0.), px(0.)), size: window.viewport_size() });
    let buttons = |window: &mut HarnessWindow| {
        ["test-answer", "test-cancel"].map(|button| window.visual.debug_bounds(button).unwrap())
    };
    let before = buttons(&mut window);
    for button in before {
        assert!(button.is_contained_within(&shown), "{button:?} is outside {shown:?}");
    }
    let message = window.visual.debug_bounds("alert-message").unwrap();
    let text = window.visual.debug_bounds("alert-message-text").unwrap();
    assert!(text.bottom() > message.bottom());

    // Further than the message is long, so it stops at its last line.
    window.wheel(message.center(), point(0., -200.));
    app.settle().unwrap();
    WorkBudget::discrete("Scroll the alert's message").check(&counter.take()).unwrap();
    let text = window.visual.debug_bounds("alert-message-text").unwrap();
    assert_eq!(text.bottom(), message.bottom());
    assert_eq!(buttons(&mut window), before);
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

/// Gives the open alert the details of an error with `causes`.
fn set_causes(
    app: &mut FakeApp,
    handle: WindowHandle<AlertFixture>,
    causes: impl Into<SharedString>,
) {
    let causes = causes.into();
    handle
        .update(&mut app.cx, |fixture, _, cx| {
            fixture.causes = Some(causes);
            cx.notify();
        })
        .unwrap();
    app.settle().unwrap();
}

/// The launch and update notices show their alert in a window of this size.
#[gpui::test]
async fn long_causes_leave_a_short_message_in_full(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (handle, mut window, _) = open_alert(&app, AlertButtonRole::Action, "OK", MESSAGE).await;
    window.resize(size(px(480.), px(360.)));
    let causes = (1..=20).map(|line| format!("Cause {line}.")).collect::<Vec<_>>().join("\n");
    set_causes(&mut app, handle, causes);
    let shown = window
        .visual
        .update(|window, _| Bounds { origin: point(px(0.), px(0.)), size: window.viewport_size() });
    assert_eq!(shown.size, size(px(480.), px(360.)));
    let panel = window.visual.debug_bounds("alert").unwrap();
    assert!(panel.is_contained_within(&shown), "{panel:?} is outside {shown:?}");
    let message = window.visual.debug_bounds("alert-message").unwrap();
    let text = window.visual.debug_bounds("alert-message-text").unwrap();
    assert_eq!(message.size.height, text.size.height);
    let causes = window.visual.debug_bounds("alert-causes").unwrap();
    for part in [causes, window.visual.debug_bounds("test-answer").unwrap()] {
        assert!(part.is_contained_within(&panel), "{part:?} is outside {panel:?}");
    }
    assert!(message.bottom() <= causes.top());
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

/// Presses `key` on an alert whose first answer is in `role`, one with `causes` when there are
/// any, and checks that the alert takes `answered`.
async fn assert_a_key_answers(
    message: impl Into<SharedString>,
    causes: Option<&'static str>,
    role: AlertButtonRole,
    key: &'static str,
    answered: &'static str,
) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (handle, mut window, counter) = open_alert(&app, role, "OK", message).await;
    if let Some(causes) = causes {
        set_causes(&mut app, handle, causes);
        counter.take();
    }
    window.shortcut(key);
    app.settle().unwrap();
    WorkBudget::discrete("Answer the alert with a key").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| handle.read(cx).unwrap().answers.clone()), [answered]);
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

const CAUSES: &str = "SqliteFailure(DatabaseBusy)\ndatabase is locked";

#[gpui::test]
async fn return_answers_an_alert_with_a_long_message(_cx: &mut TestAppContext) {
    assert_a_key_answers(long_message(), None, AlertButtonRole::Action, "enter", "answer").await;
}

#[gpui::test]
async fn escape_cancels_an_alert_with_a_long_message(_cx: &mut TestAppContext) {
    let role = AlertButtonRole::Destructive;
    assert_a_key_answers(long_message(), None, role, "escape", "cancel").await;
}

#[gpui::test]
async fn return_answers_an_alert_with_causes(_cx: &mut TestAppContext) {
    let role = AlertButtonRole::Action;
    assert_a_key_answers(MESSAGE, Some(CAUSES), role, "enter", "answer").await;
}

#[gpui::test]
async fn escape_cancels_an_alert_with_causes(_cx: &mut TestAppContext) {
    let role = AlertButtonRole::Destructive;
    assert_a_key_answers(MESSAGE, Some(CAUSES), role, "escape", "cancel").await;
}
