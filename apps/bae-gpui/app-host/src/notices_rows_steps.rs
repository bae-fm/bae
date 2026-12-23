mod codes;
mod rows_links;
mod side_pause;

use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    theme::{GpuiTheme, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_alert, focus, view_work_counter::ViewWorkCounter, GpuiMenuItem,
    GpuiNotice, NoticeAction, NoticeDetails, NoticeDismiss, NoticeHeading, NoticeLook,
    NoticeOpening, NoticeRow, Presentations,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_services::web_links::{open_website, WebLinkError};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, Styled, TestAppContext, Window,
    WindowAppearance,
};

use crate::{test_strings::english, FakeApp};

/// A window of one drawing, for a component that its caller draws as a value.
struct Stage<F: 'static>(F);

impl<F: Fn(&mut Window, &mut App) -> AnyElement + 'static> Render for Stage<F> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let drawing = (self.0)(window, cx);
        ViewWorkCounter::root(div().size_full().child(drawing), cx)
    }
}

pub(crate) async fn stage(
    app: &FakeApp,
    draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> HarnessWindow {
    let opening =
        app.cx.update(|cx| cx.open_window(Default::default(), |_, cx| cx.new(|_| Stage(draw))));
    app.cx.run_until_parked();
    let mut window = HarnessWindow::new(opening.await.unwrap().into(), &app.cx);
    window.set_viewport();
    app.cx.run_until_parked();
    window
}

/// A window whose root draws over its content the stack that opens its menus,
/// sheets and alerts.
struct Stacked<F: 'static> {
    stack: Entity<Presentations>,
    root: FocusHandle,
    draw: F,
}

impl<F: Fn(&Entity<Presentations>, &mut Window, &mut App) -> AnyElement + 'static> Render
    for Stacked<F>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let drawing = (self.draw)(&self.stack, window, cx);
        let content = div().size_full().relative().child(drawing).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

async fn stacked(
    app: &FakeApp,
    draw: impl Fn(&Entity<Presentations>, &mut Window, &mut App) -> AnyElement + 'static,
) -> (HarnessWindow, Entity<Presentations>) {
    let opening = app.cx.update(|cx| {
        cx.open_window(Default::default(), |window, cx| {
            let window_theme = GpuiWindowTheme::fixed(theme(), cx);
            let strings = cx.new(|_| english());
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), window_theme, strings, true, window, cx)
            });
            cx.new(|_| Stacked { stack, root, draw })
        })
    });
    app.cx.run_until_parked();
    let handle = opening.await.unwrap();
    let stack = app
        .cx
        .update(|cx| handle.update(cx, |stacked, _, _| stacked.stack.clone()))
        .expect("the window is open");
    let mut window = HarnessWindow::new(handle.into(), &app.cx);
    window.set_viewport();
    window.visual.update(|window, _| window.activate_window());
    app.cx.run_until_parked();
    (window, stack)
}

pub(crate) fn close(mut window: HarnessWindow) {
    window.visual.update(|window, _| window.remove_window());
}

pub(crate) fn theme() -> GpuiTheme {
    GpuiTheme::resolve(Default::default(), WindowAppearance::Light)
}

/// The focus of one control, kept while its window draws again.
fn focus(key: &'static str, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.use_keyed_state(key, cx, |_, cx| cx.focus_handle()).read(cx).clone()
}

/// What the person's presses asked for, in order.
#[derive(Clone, Default)]
pub(crate) struct Asked(Rc<RefCell<Vec<&'static str>>>);

impl Asked {
    pub(crate) fn press(&self, what: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
        let asked = self.clone();
        move |_, _| asked.0.borrow_mut().push(what)
    }

    pub(crate) fn take(&self) -> Vec<&'static str> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

fn warning(id: &'static str) -> GpuiNotice {
    let heading = NoticeHeading::Titled {
        title: "Audio left out".into(),
        advice: Some("No track on this release matches these files.".into()),
        listed: Vec::new(),
    };
    GpuiNotice::new(id, heading, StatusTone::Warning, NoticeLook::Filled(Default::default()))
}

#[gpui::test]
async fn refused_address_opens_nothing(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut window = stage(&app, |_, _| div().into_any_element()).await;
    for address in ["file:///tmp/notes", "ftp://example.com/notes", "mailto:a@example.com"] {
        let opened = window.visual.update(|window, cx| {
            open_website(address.parse().expect("a valid address"), window, cx)
        });
        assert_eq!(opened.await, Err(WebLinkError::Refused), "{address}");
    }
    close(window);
    app.finish();
}

#[gpui::test]
async fn button_adds_no_height(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let strings = english();
    let mut window = stage(&app, move |window, cx| {
        let plain = warning("plain");
        let mut with_button = warning("with-button");
        let control =
            Control::new("pick", "Pick another release…", &focus("pick-focus", window, cx));
        with_button.action = Some(NoticeAction::new(control, |_, _| ()));
        div()
            .w(px(600.))
            .child(div().debug_selector(|| "plain".into()).child(plain.element(
                theme(),
                &strings,
                cx,
            )))
            .child(div().debug_selector(|| "with-button".into()).child(with_button.element(
                theme(),
                &strings,
                cx,
            )))
            .into_any_element()
    })
    .await;

    let plain = window.visual.debug_bounds("plain").unwrap();
    let with_button = window.visual.debug_bounds("with-button").unwrap();
    assert!(window.visual.debug_bounds("pick").is_some());
    assert_eq!(with_button.size.height, plain.size.height);
    close(window);
    app.finish();
}

#[gpui::test]
async fn each_way_in_and_out_answers_alone(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let strings = english();
    let asked = Asked::default();
    let drawn = asked.clone();
    let mut window = stage(&app, move |window, cx| {
        let line = NoticeHeading::Line(SharedString::from("Could not reach the cloud."));
        let look = NoticeLook::Filled(Default::default());
        let mut buttons = GpuiNotice::new("sync", line, StatusTone::Danger, look);
        let retry = Control::new("sync-retry", "Retry", &focus("retry-focus", window, cx));
        buttons.action = Some(NoticeAction::new(retry, drawn.press("retry")));
        buttons.details = Some(NoticeDetails {
            opening: NoticeOpening::Button,
            focus: focus("details-focus", window, cx),
            tab_stop: true,
            open: Rc::new(drawn.press("details")),
        });
        let line = NoticeHeading::Line(SharedString::from("Could not close the library"));
        let dismiss = NoticeDismiss {
            focus: focus("dismiss-focus", window, cx),
            press: Rc::new(drawn.press("dismiss")),
        };
        let look = NoticeLook::Quiet(NoticeRow { dismiss: Some(dismiss), ..Default::default() });
        let mut row = GpuiNotice::new("close", line, StatusTone::Danger, look);
        row.details = Some(NoticeDetails {
            opening: NoticeOpening::Row,
            focus: focus("row-focus", window, cx),
            tab_stop: true,
            open: Rc::new(drawn.press("row")),
        });
        div()
            .w(px(600.))
            .child(buttons.element(theme(), &strings, cx))
            .child(row.element(theme(), &strings, cx))
            .into_any_element()
    })
    .await;

    for (id, what) in [
        ("sync-retry", "retry"),
        ("sync-details", "details"),
        ("close-dismiss", "dismiss"),
        ("close-open", "row"),
    ] {
        counter.take();
        window.click(id);
        app.cx.run_until_parked();
        assert_eq!(asked.take(), [what], "a click on {id}");
        WorkBudget::discrete("Answer a notice").check(&counter.take()).unwrap();
    }
    // A row that opens its causes has no Details button.
    assert!(window.visual.debug_bounds("close-details").is_none());
    close(window);
    app.finish();
}

#[gpui::test]
async fn a_notice_choice_opens_its_targets(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let strings = english();
    let asked = Asked::default();
    let drawn = asked.clone();
    let (mut window, _) = stacked(&app, move |stack, window, cx| {
        let line = NoticeHeading::Line(SharedString::from("Already in your library."));
        let look = NoticeLook::Filled(Default::default());
        let mut notice = GpuiNotice::new("filed", line, StatusTone::Warning, look);
        let control = Control::new("view", "View in library", &focus("view-focus", window, cx));
        let choices = vec![
            GpuiMenuItem::new("First album", drawn.press("first")),
            GpuiMenuItem::new("Second album", drawn.press("second")),
        ];
        notice.action = Some(NoticeAction::choices(control, choices, stack));
        div().w(px(600.)).child(notice.element(theme(), &strings, cx)).into_any_element()
    })
    .await;

    counter.take();
    window.click("view");
    app.cx.run_until_parked();
    WorkBudget::discrete("Open a notice's choices").check(&counter.take()).unwrap();
    assert!(asked.take().is_empty());
    window.click("menu-line-1");
    app.cx.run_until_parked();
    WorkBudget::discrete("Pick a notice's target").check(&counter.take()).unwrap();
    assert_eq!(asked.take(), ["second"]);
    assert!(window.visual.debug_bounds("menu-face-0").is_none(), "the menu closed");
    close(window);
    app.finish();
}

#[gpui::test]
async fn details_open_in_the_windows_stack(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let strings = english();
    let line = DisplayError::new("Could not reach the cloud.".into());
    assert!(
        error_details_alert(&line, line.line.clone().into(), None, &strings).is_none(),
        "a failure its own line states whole opens nothing"
    );
    let titled: SharedString = "Key not checked".into();
    let request = error_details_alert(&line, titled, Some("Your key is saved.".into()), &strings)
        .expect("a titled notice leaves the line to Details");
    let (mut window, stack) = stacked(&app, |_, _, _| div().into_any_element()).await;
    window.visual.update(|window, cx| {
        stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    });
    app.cx.run_until_parked();
    window.activate_accessibility();
    app.cx.run_until_parked();
    let tree = window.tree().to_string();
    for words in ["Key not checked", "Your key is saved."] {
        assert!(tree.contains(words), "{words}");
    }
    // The line the title replaces is among the causes, which Copy takes whole.
    window.click("alert-copy");
    let copied = app.cx.update(|cx| cx.read_from_clipboard()).and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("Could not reach the cloud."));
    window.click("alert-answer-0");
    app.cx.run_until_parked();
    assert!(window.visual.debug_bounds("alert").is_none());
    close(window);
    app.finish();
}
