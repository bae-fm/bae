use std::{rc::Rc, time::Duration};

use bae_gpui_bae_kit::{
    capture_warn_logs,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, AlertAnswer, AlertButtonRole,
    AlertRequest, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiSpinner,
    MotionSettings, PopoverPlacement, PopoverRequest, PresentationId, Presentations, SheetFace,
    SheetRequest, WindowAction,
};
use bae_gpui_components::{GpuiSearchField, GpuiSheet, SearchFieldKind, SheetLayout};
use bae_gpui_document_viewer::GpuiDocumentViewer;
use bae_gpui_form_fields::{EditorOptions, InputKind};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, size, AnyView, App, AppContext, Bounds, ClipboardItem, Context, Entity,
    FocusHandle, Focusable, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement, Styled, TestAppContext, Window,
};

use super::error_order::{open_app, report, Opened, CLOUD};
use super::stage::{lines, Answers, Fixture};
use crate::component_window::takes_clicks;
use crate::layer_window::LayerWindow;
use crate::painted_scene::{Painted, Painter, SCALE};
use crate::test_strings::strings_in;

/// Open an alert whose buttons answer into `answers`.
fn open_alert(stage: &mut Fixture, title: &'static str) -> PresentationId {
    raise_alert(stage, title, false)
}

fn raise_alert(stage: &mut Fixture, title: &'static str, states_failure: bool) -> PresentationId {
    let request = alert_request(&stage.answers, title, states_failure);
    stage
        .update(|stage, window, cx| {
            stage.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx))
        })
        .expect("the alert opens")
}

fn alert_request(answers: &Answers, title: &'static str, states_failure: bool) -> AlertRequest {
    let answer = |label: &'static str, role: AlertButtonRole| {
        let answers = answers.clone();
        let name = label.to_lowercase();
        AlertAnswer {
            label: label.into(),
            role,
            choose: Rc::new(move |_, _| answers.borrow_mut().push(name.clone())),
        }
    };
    AlertRequest {
        title: title.into(),
        message: Some("The library stays in the cloud.".into()),
        details: None,
        suppression: None,
        answers: vec![
            answer("Remove", AlertButtonRole::Action),
            answer("Cancel", AlertButtonRole::Cancel),
        ],
        states_failure,
    }
}

/// Open a sheet of a fixed height over `content`, noting whether it is covered.
fn open_sheet(
    stage: &mut Fixture,
    content: impl FnOnce(&mut Window, &mut App) -> (AnyView, FocusHandle),
) -> PresentationId {
    let answers = stage.answers.clone();
    stage.update(|stage, window, cx| open_sheet_on(&stage.stack, answers, content, window, cx))
}

/// [`open_sheet`] over the window of `stack`, whose cancel answers into `answers`.
fn open_sheet_on(
    stack: &Entity<Presentations>,
    answers: Answers,
    content: impl FnOnce(&mut Window, &mut App) -> (AnyView, FocusHandle),
    window: &mut Window,
    cx: &mut App,
) -> PresentationId {
    let (content, focus) = content(window, cx);
    let face: SheetFace = Rc::new(move |covered, window, _| {
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        GpuiSheet {
            width: px(460.),
            layout: SheetLayout::Fixed { height: px(700.), name: Some("Set up".into()) },
            content: div()
                .debug_selector(move || if covered { "covered-sheet" } else { "open-sheet" }.into())
                .flex_1()
                .child(content.clone())
                .into_any_element(),
            footer: None,
            theme,
            dimmed: covered,
        }
        .into_any_element()
    });
    let weak = stack.downgrade();
    let shown = Rc::new(std::cell::Cell::new(None::<PresentationId>));
    let cancelled = shown.clone();
    let cancel: WindowAction = Rc::new(move |window, cx| {
        if let (Some(stack), Some(id)) = (weak.upgrade(), cancelled.get()) {
            stack.update(cx, |stack, cx| stack.withdraw(id, window, cx));
            answers.borrow_mut().push("closed the sheet".to_owned());
        }
    });
    let id = stack.update(cx, |stack, cx| {
        let request =
            SheetRequest { face, focus, cancel: Some(cancel), scrim: true, independent: false };
        stack.open_sheet(request, window, cx)
    });
    shown.set(Some(id));
    id
}

/// Withdraw the alert `id`, as the code that opened it does.
fn withdraw_alert(stage: &mut Fixture, id: PresentationId) {
    stage.layers.component.update("Withdraw the alert", |stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw(id, window, cx));
    });
}

/// A sheet's content: a field, a button that is off and a button that a busy sheet turns off.
struct SheetContent {
    field: Entity<GpuiSearchField>,
    off: FocusHandle,
    close: FocusHandle,
    /// The sheet's default button, which answers into the answers, when it has one.
    done: Option<(FocusHandle, Answers)>,
    busy: bool,
}

impl Render for SheetContent {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        let button = |control: Control| {
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(control, theme, ButtonAction::Press, |_, _| {}, cx)
        };
        div()
            .flex()
            .flex_col()
            .child(self.field.clone())
            .child(button(Control::new("off", "Off", &self.off).enabled(false)))
            .child(button(Control::new("close", "Close", &self.close).enabled(!self.busy)))
            .children(self.done.as_ref().map(|(done, answers)| {
                let answers = answers.clone();
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("done", "Done", done).enabled(!self.busy),
                        theme,
                        ButtonAction::Default,
                        move |_, _| answers.borrow_mut().push("done".to_owned()),
                        cx,
                    )
            }))
    }
}

fn search_field(window: &mut Window, cx: &mut App) -> Entity<GpuiSearchField> {
    let theme = GpuiTheme::resolve(Default::default(), window.appearance());
    let theme = GpuiWindowTheme::fixed(theme, cx);
    cx.new(|cx| {
        let options = EditorOptions {
            id: "search".into(),
            label: "Search".into(),
            placeholder: "Search".into(),
            input: InputKind::Text,
        };
        GpuiSearchField::new(
            SearchFieldKind::Search,
            options,
            String::new(),
            theme,
            cx.new(|_| crate::test_strings::english()),
            window,
            cx,
        )
    })
}

fn sheet_content(window: &mut Window, cx: &mut App) -> (AnyView, FocusHandle) {
    let (content, close) = sheet_view(window, cx);
    (content.into(), close)
}

fn sheet_view(window: &mut Window, cx: &mut App) -> (Entity<SheetContent>, FocusHandle) {
    let field = search_field(window, cx);
    let content = cx.new(|cx| {
        let (off, close) = (cx.focus_handle(), cx.focus_handle());
        SheetContent { field, off, close, done: None, busy: false }
    });
    let close = content.read(cx).close.clone().tab_stop(true);
    (content, close)
}

#[gpui::test]
async fn an_alert_is_a_sheet_on_its_window(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let next = stage.bounds("next").center();
    let id = open_alert(&mut stage, "Remove Home music?");
    let panel = stage.bounds("alert");
    assert!(panel.center().x == px(400.) && panel.top() > px(0.), "{panel:?}");
    stage.click_at(next);
    assert!(stage.answers().is_empty(), "the window behind takes no click");
    stage.keys("tab");
    stage.keys("tab");
    stage.keys("tab");
    stage.layers.component.input.press_space();
    stage.settle();
    assert_eq!(stage.answers().len(), 1, "Tab stays on the alert's buttons");
    assert_ne!(stage.answers(), ["next"]);
    assert!(!stage.is_open(id));

    let answered = stage.answers();
    let id = open_alert(&mut stage, "Remove Home music?");
    withdraw_alert(&mut stage, id);
    assert!(!stage.is_open(id));
    assert!(stage.layers.component.input.visual.debug_bounds("alert").is_none());
    assert_eq!(stage.answers(), answered, "closing presses no button");
    stage.finish();
}

#[gpui::test]
async fn a_button_answers_the_alert(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let id = open_alert(&mut stage, "Remove Home music?");
    stage.input("Press Remove", |window| window.click("alert-answer-0"));
    assert_eq!(stage.answers(), ["remove"]);
    assert!(!stage.is_open(id));
    assert!(stage.opener_is_focused());
    stage.finish();
}

/// The words of each text a screen reader reads in the window.
fn texts_read(stage: &mut Fixture) -> Vec<String> {
    stage
        .layers
        .component
        .input
        .read_aria()
        .iter()
        .filter(|aria| aria["role"] == "Label")
        // A block of text ties its last words together with a space that does not break.
        .filter_map(|aria| aria["value"].as_str().map(|words| words.replace('\u{a0}', " ")))
        .collect()
}

#[gpui::test]
async fn a_screen_reader_reads_an_alerts_title_and_message(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    stage.layers.component.input.activate_accessibility();
    open_alert(&mut stage, "Remove Home music?");
    let texts = texts_read(&mut stage);
    let said = ["Remove Home music?", "The library stays in the cloud."];
    assert!(texts.windows(2).any(|pair| pair == said), "{texts:?}");
    stage.finish();
}

#[gpui::test]
async fn a_long_message_is_read_whole(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    stage.layers.component.input.activate_accessibility();
    let message = (1..=200)
        .map(|line| format!("Line {line} of a long message."))
        .collect::<Vec<_>>()
        .join("\n");
    let mut request = alert_request(&stage.answers, "Error", false);
    request.message = Some(message.clone().into());
    stage
        .update(|stage, window, cx| {
            stage.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx))
        })
        .expect("the alert opens");
    let texts = texts_read(&mut stage);
    assert_eq!(texts.iter().filter(|words| **words == message).count(), 1, "{texts:?}");
    stage.finish();
}

/// A view that holds the window's stack, as a sheet's view does to open alerts over itself.
struct HoldsStack {
    _stack: Entity<Presentations>,
}

impl Render for HoldsStack {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div()
    }
}

#[gpui::test]
async fn closing_the_window_releases_an_open_sheets_view(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let cx = &stage.layers.component.app.cx;
    let stack = stage.layers.view.read_with(cx, |view, _| view.stack.clone());
    let held = stage.layers.component.app.cx.update(|cx| cx.new(|_| HoldsStack { _stack: stack }));
    let released = held.downgrade();
    open_sheet(&mut stage, move |_, cx| (held.into(), cx.focus_handle()));
    stage.finish();
    assert!(released.upgrade().is_none(), "the sheet's view outlived its window");
}

#[gpui::test]
async fn an_alert_goes_with_its_sheet(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let sheet = open_sheet(&mut stage, sheet_content);
    let alert = open_alert(&mut stage, "Remove Home music?");
    stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw(sheet, window, cx))
    });
    assert!(!stage.is_open(sheet) && !stage.is_open(alert));
    assert_eq!(stage.answers(), ["cancel"], "a confirmation closes as cancelled");
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn a_failure_alert_outlives_its_sheet(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let sheet = open_sheet(&mut stage, sheet_content);
    let failure = raise_alert(&mut stage, "Something went wrong.", true);
    let confirmation = open_alert(&mut stage, "Remove Home music?");
    stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw(sheet, window, cx))
    });
    assert!(stage.is_open(failure));
    assert!(!stage.is_open(sheet) && !stage.is_open(confirmation));
    assert_eq!(stage.answers(), ["cancel"]);
    // The alert that stayed has the keys, and gives them to the sheet's opener.
    stage.keys("enter");
    assert_eq!(stage.answers(), ["cancel", "remove"]);
    assert!(!stage.is_open(failure));
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn stacked_failure_alerts_stay_when_their_sheet_closes(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let sheet = open_sheet(&mut stage, sheet_content);
    let first = raise_alert(&mut stage, "Something went wrong.", true);
    let second = raise_alert(&mut stage, "Could not reach the cloud.", true);

    stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw(sheet, window, cx))
    });

    assert!(!stage.is_open(sheet));
    assert!(stage.is_open(first) && stage.is_open(second));
    // The second is on top, so it has the keys.
    stage.keys("enter");
    assert!(stage.is_open(first) && !stage.is_open(second));
    stage.keys("enter");
    assert!(!stage.is_open(first));
    assert_eq!(stage.answers(), ["remove", "remove"]);
    assert!(stage.opener_is_focused());
    stage.finish();
}

/// Opens a document's viewer over the window, a sheet that shows one of the release's files.
fn open_viewer(stage: &mut Fixture) -> PresentationId {
    stage.update(|stage, window, cx| {
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        let theme = GpuiWindowTheme::fixed(theme, cx);
        let strings = cx.new(|_| crate::test_strings::english());
        let (name, text) = ("Notes.txt".into(), "Recorded in one take.".into());
        let done = Rc::new(|_: &mut Window, _: &mut App| {});
        GpuiDocumentViewer::present(&stage.stack, name, text, done, strings, theme, window, cx)
    })
}

#[gpui::test]
async fn a_failure_alert_outlives_its_layer(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let viewer = open_viewer(&mut stage);
    let failure = raise_alert(&mut stage, "Could not reach the cloud.", true);

    stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw(viewer, window, cx))
    });

    assert!(!stage.is_open(viewer) && stage.is_open(failure));
    stage.keys("enter");
    assert_eq!(stage.answers(), ["remove"]);
    assert!(!stage.is_open(failure));
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn a_failure_alert_outlives_the_sheet_under_its_layer(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let sheet = open_sheet(&mut stage, sheet_content);
    let viewer = open_viewer(&mut stage);
    let failure = raise_alert(&mut stage, "Could not reach the cloud.", true);

    stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw(sheet, window, cx))
    });

    assert!(!stage.is_open(sheet) && !stage.is_open(viewer));
    assert!(stage.is_open(failure));
    stage.keys("enter");
    assert_eq!(stage.answers(), ["remove"]);
    assert!(!stage.is_open(failure));
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn stacked_failure_alerts_outlive_their_layer(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let viewer = open_viewer(&mut stage);
    let first = raise_alert(&mut stage, "Could not reach the cloud.", true);
    let second = raise_alert(&mut stage, "Could not play the file.", true);

    stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw(viewer, window, cx))
    });

    assert!(!stage.is_open(viewer));
    assert!(stage.is_open(first) && stage.is_open(second));
    // The second is on top, so it has the keys.
    stage.keys("enter");
    assert!(stage.is_open(first) && !stage.is_open(second));
    stage.keys("enter");
    assert!(!stage.is_open(first));
    assert_eq!(stage.answers(), ["remove", "remove"]);
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn withdrawing_all_leaves_a_failures_alert(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let below = open_alert(&mut stage, "Remove Home music?");
    let sheet = open_sheet(&mut stage, sheet_content);
    let failure = raise_alert(&mut stage, "Something went wrong.", true);
    let over = open_alert(&mut stage, "Remove Home music?");
    stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw_all_but_failures(window, cx))
    });
    assert!(stage.is_open(failure));
    assert!(!stage.is_open(below) && !stage.is_open(sheet) && !stage.is_open(over));
    assert_eq!(stage.answers(), ["cancel", "cancel"]);
    stage.keys("enter");
    assert!(!stage.is_open(failure));
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn a_closing_alert_leaves_the_keys_in_a_sheet_whose_button_is_off(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let held = Rc::new(std::cell::RefCell::new(None));
    let view = held.clone();
    let sheet = open_sheet(&mut stage, move |window, cx| {
        let (content, close) = sheet_view(window, cx);
        *view.borrow_mut() = Some(content.clone());
        (content.into(), close)
    });
    let content = held.borrow().clone().expect("the sheet has its content");
    // The button with the keys turns off as the alert opens over it.
    let request = alert_request(&stage.answers, "Remove Home music?", false);
    stage.update(|stage, window, cx| {
        content.update(cx, |content, cx| {
            content.busy = true;
            cx.notify();
        });
        stage.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    });
    stage.input("Cancel the alert", |window| window.shortcut("escape"));
    stage.input("Cancel the sheet", |window| window.shortcut("escape"));
    assert_eq!(stage.answers(), ["cancel", "closed the sheet"]);
    assert!(!stage.is_open(sheet));
    assert!(stage.layers.component.input.visual.debug_bounds("open-sheet").is_none());
    stage.finish();
}

#[gpui::test]
async fn return_presses_the_sheets_default_button_alone(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    stage.update(|stage, _, cx| {
        stage.next_is_default = true;
        cx.notify();
    });
    let held = Rc::new(std::cell::RefCell::new(None));
    let view = held.clone();
    let answers = stage.answers.clone();
    open_sheet(&mut stage, move |window, cx| {
        let (content, close) = sheet_view(window, cx);
        content.update(cx, |content, cx| content.done = Some((cx.focus_handle(), answers)));
        *view.borrow_mut() = Some(content.clone());
        (content.into(), close)
    });
    let content = held.borrow().clone().expect("the sheet has its content");

    stage.input("Press Return on another button", |window| window.shortcut("enter"));
    assert_eq!(stage.answers(), ["done"]);
    stage.bounds("open-sheet");

    stage.keys("shift-tab");
    stage.input("Press Return in a field", |window| window.shortcut("enter"));
    assert_eq!(stage.answers(), ["done", "done"]);
    stage.bounds("open-sheet");

    stage.update(|_, _, cx| {
        content.update(cx, |content, cx| {
            content.busy = true;
            cx.notify();
        })
    });
    stage.input("Press Return while the default is off", |window| window.shortcut("enter"));
    assert_eq!(stage.answers(), ["done", "done"]);
    stage.bounds("open-sheet");
    stage.finish();
}

#[gpui::test]
async fn return_presses_the_default_from_cancel(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    open_alert(&mut stage, "Remove Home music?");
    stage.layers.component.input.activate_accessibility();
    stage.keys("tab");
    assert_eq!(stage.layers.component.input.focused_aria()["label"], "Cancel");

    stage.input("Press Return on Cancel", |window| window.shortcut("enter"));
    assert_eq!(stage.answers(), ["remove"]);
    assert!(stage.layers.component.input.visual.debug_bounds("alert").is_none());
    stage.finish();
}

#[gpui::test]
async fn an_alert_from_a_layer_shows_on_its_panel(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let sheet = open_sheet(&mut stage, sheet_content);
    assert!(stage.layers.component.input.visual.debug_bounds("open-sheet").is_some());
    let alert = open_alert(&mut stage, "Remove Home music?");
    assert!(stage.layers.component.input.visual.debug_bounds("covered-sheet").is_some());
    stage.keys("escape");
    assert_eq!(stage.answers(), ["cancel"]);
    assert!(!stage.is_open(alert) && stage.is_open(sheet));
    stage.finish();
}

#[gpui::test]
async fn the_error_alert_shows_over_the_sheet(_cx: &mut TestAppContext) {
    let (mut app, alert) = open_app().await;
    let mut main = Opened::open(&app, &alert).await;
    let sheet = main.window.visual.update(|window, cx| {
        open_sheet_on(&main.stack, Answers::default(), sheet_content, window, cx)
    });
    app.settle().unwrap();
    report(&mut app, &alert, main.id, CLOUD);
    assert_eq!(main.says().as_deref(), Some(CLOUD));
    assert!(main.window.visual.debug_bounds("covered-sheet").is_some());
    main.answer(&mut app);
    assert_eq!(main.says(), None);
    assert!(main.window.visual.update(|_, cx| main.stack.read(cx).is_open(sheet)));
    main.remove();
    app.finish();
}

#[gpui::test]
async fn the_caller_does_not_read_the_binding(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let request = alert_request(&stage.answers, "Error", false);
    let mut raised = None;
    stage.layers.component.update("Raise an alert", |stage, window, cx| {
        raised = stage.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    });
    let id = raised.expect("the alert opens");
    assert!(stage.is_open(id));
    withdraw_alert(&mut stage, id);
    assert!(!stage.is_open(id));
    assert!(stage.answers().is_empty());
    stage.finish();
}

#[gpui::test]
async fn an_alert_asked_for_at_first_build_is_raised(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open_asking("en-US", |stage, window, cx| {
        let request = alert_request(&stage.answers, "Error", false);
        stage
            .stack
            .update(cx, |stack, cx| stack.open_alert(request, window, cx))
            .expect("the alert opens");
    })
    .await;
    assert!(stage.layers.component.input.visual.debug_bounds("alert").is_some());
    stage.finish();
}

#[gpui::test]
async fn layer_over_view_in_no_window(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let log = capture_warn_logs(|| {
        let opened = stage.update(|stage, window, cx| {
            let content = cx.new(|_| gpui::Empty);
            let request = PopoverRequest {
                anchor: Default::default(),
                placement: PopoverPlacement::Trailing,
                width: px(200.),
                flush: false,
                content: content.into(),
                focus: cx.focus_handle(),
            };
            stage.stack.update(cx, |stack, cx| stack.open_popover(request, window, cx))
        });
        assert_eq!(opened, None);
    });
    assert!(log.contains("a popover with no control to stand beside"), "{log}");
    stage.finish();
}

#[gpui::test]
async fn refresh_of_missing_layer(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let id = stage.menu_under_opener(lines(1, &answers));
    stage.keys("escape");
    let log = capture_warn_logs(|| {
        stage.update(|stage, _, cx| {
            stage.stack.update(cx, |stack, _| stack.return_keys_to(id, &stage.next));
        })
    });
    assert!(log.contains("which is not open"), "{log}");
    stage.finish();
}

#[gpui::test]
async fn withdrawing_a_closed_menu_again_changes_nothing(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let id = stage.menu_under_opener(lines(1, &answers));
    stage.keys("escape");
    assert!(stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| {
            stack.withdraw(id, window, cx);
            stack.menu(id).is_none()
        })
    }));
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn a_popover_closes_on_escape_and_an_outside_press(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    for escape in [true, false] {
        let anchor = stage.bounds("opener");
        let id = stage
            .update(|stage, window, cx| {
                let (content, focus) = sheet_content(window, cx);
                let request = PopoverRequest {
                    anchor,
                    placement: PopoverPlacement::Centred,
                    width: px(280.),
                    flush: false,
                    content,
                    focus,
                };
                stage.stack.update(cx, |stack, cx| stack.open_popover(request, window, cx))
            })
            .expect("the popover opens");
        let face = stage.bounds("popover");
        assert_eq!(face.top() - anchor.bottom(), ThemeSpace::RELATED, "{face:?} under {anchor:?}");
        stage.click_at(face.center());
        assert!(stage.is_open(id), "a press inside leaves it open");
        if escape {
            stage.keys("escape");
        } else {
            stage.click_at(point(px(700.), px(500.)));
        }
        assert!(!stage.is_open(id));
    }
    assert!(stage.answers().is_empty());
    stage.finish();
}

#[gpui::test]
async fn the_arrow_points_at_its_control_from_right_to_left(_cx: &mut TestAppContext) {
    // The boards set the arrow 40 points from the trailing edge, which is the
    // left one in Arabic.
    let mut stage = Fixture::open_in("ar").await;
    let anchor = Bounds::new(point(px(340.), px(100.)), size(px(120.), px(22.)));
    stage
        .update(|stage, window, cx| {
            let (content, focus) = sheet_content(window, cx);
            let request = PopoverRequest {
                anchor,
                placement: PopoverPlacement::Trailing,
                width: px(280.),
                flush: false,
                content,
                focus,
            };
            stage.stack.update(cx, |stack, cx| stack.open_popover(request, window, cx))
        })
        .expect("the popover opens");
    let face = stage.bounds("popover");
    assert_eq!(face.left(), anchor.center().x - px(40.));
    assert!(face.top() >= anchor.bottom(), "{face:?} under {anchor:?}");
    stage.finish();
}

/// What a window in `language` paints with a popover from `control` open.
fn paint_a_popover_from(control: Bounds<Pixels>, language: &'static str) -> Painted {
    Painter::new().paint(move |window, cx| {
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        let theme = GpuiWindowTheme::fixed(theme, cx);
        let strings = strings_in(language).into_entity(cx);
        let root = cx.focus_handle();
        let stack = cx.new(|cx| Presentations::new(root, theme, strings, true, window, cx));
        let request = PopoverRequest {
            anchor: control,
            placement: PopoverPlacement::Trailing,
            width: px(280.),
            flush: false,
            content: cx.new(|_| gpui::Empty).into(),
            focus: cx.focus_handle(),
        };
        stack
            .update(cx, |stack, cx| stack.open_popover(request, window, cx))
            .expect("the popover opens");
        stack
    })
}

/// How far the popover's face is from the window's left edge, in points.
fn face_left(painted: &Painted) -> f32 {
    let widths = painted.quads.iter().map(|quad| quad.bounds);
    let face = widths.max_by(|a, b| a.size.width.as_f32().total_cmp(&b.size.width.as_f32()));
    face.expect("the popover paints its face").origin.x.as_f32() / SCALE
}

/// How far the tip of the popover's arrow, which points up, is from the window's left edge, in
/// points.
fn arrow_tip(painted: &Painted) -> f32 {
    let ends = painted.paths.iter().flat_map(|path| &path.curve_ends);
    let tip = ends.min_by(|a, b| a.y.total_cmp(&b.y));
    tip.expect("the popover paints its arrow").x / SCALE
}

#[test]
fn a_popover_moved_aside_points_at_its_control_in_hebrew() {
    // So near the left edge that the popover would pass it from either side of the control.
    let control = Bounds::new(point(px(12.), px(100.)), size(px(24.), px(22.)));
    let english = paint_a_popover_from(control, "en-US");
    let hebrew = paint_a_popover_from(control, "he");
    // The window's margin is 4 points.
    assert_eq!([face_left(&english), face_left(&hebrew)], [4., 4.]);
    assert_eq!([arrow_tip(&english), arrow_tip(&hebrew)], [24., 24.]);
}

#[gpui::test]
async fn resize_builds_no_content(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    open_sheet(&mut stage, sheet_content);
    assert_eq!(stage.bounds("sheet").size.height, px(600. - 40.));
    // A resize draws the window again, and each view in it once.
    stage.layers.component.counted(WorkBudget::resize("Resize under a sheet"), |window| {
        window.resize(size(px(700.), px(500.)))
    });
    assert_eq!(stage.bounds("sheet").size.height, px(500. - 40.));
    stage.finish();
}

/// A sheet's content that waits.
struct WaitingContent {
    focus: FocusHandle,
}

impl Render for WaitingContent {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        div().track_focus(&self.focus).child(GpuiSpinner::named_only("Loading", theme))
    }
}

#[gpui::test]
async fn a_frozen_spinner_over_a_sheet_asks_for_no_draw(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    stage.update(|_, _, cx| {
        let motion = MotionSettings::default();
        motion.set_fixed(true, cx);
        cx.set_global(motion);
    });
    open_sheet(&mut stage, |_, cx| {
        let focus = cx.focus_handle();
        let content = cx.new(|_| WaitingContent { focus: focus.clone() });
        (content.into(), focus)
    });
    let budget = WorkBudget::discrete("A frozen spinner over a sheet")
        .allow_draws(0, "frozen motion moves nothing");
    stage
        .layers
        .component
        .app
        .counted(budget, |app| app.cx.background_executor.advance_clock(Duration::from_secs(1)));
    stage.finish();
}

#[gpui::test]
async fn panel_follows_and_keeps_key(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let sheet = open_sheet(&mut stage, sheet_content);
    stage.layers.component.input.resize(size(px(700.), px(500.)));
    stage.settle();
    assert_eq!(stage.bounds("sheet").center().x, px(350.));
    // A press on the window behind the sheet leaves the keys with the sheet.
    let next = stage.bounds("next").center();
    assert!(!stage.bounds("sheet").contains(&next), "{next:?} is beside the sheet");
    stage.click_at(next);
    stage.keys("escape");
    assert_eq!(stage.answers(), ["closed the sheet"]);
    assert!(!stage.is_open(sheet));
    stage.finish();
}

#[gpui::test]
async fn panel_covers_the_presenting_view(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let next = stage.bounds("next").center();
    open_sheet(&mut stage, sheet_content);
    stage.click_at(next);
    assert!(stage.answers().is_empty());
    stage.finish();
}

#[gpui::test]
async fn stack_withdraws_top_down(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let sheet = open_sheet(&mut stage, sheet_content);
    let alert = open_alert(&mut stage, "Remove Home music?");
    stage.keys("escape");
    assert!(stage.is_open(sheet) && !stage.is_open(alert));
    stage.keys("escape");
    assert!(!stage.is_open(sheet));
    assert_eq!(stage.answers(), ["cancel", "closed the sheet"]);
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn closing_the_window_withdraws_its_entries(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    open_sheet(&mut stage, sheet_content);
    raise_alert(&mut stage, "Something went wrong.", true);
    let answers = stage.answers.clone();
    let stack = stage.update(|stage, _, _| stage.stack.downgrade());
    let LayerWindow { view, mut component } = stage.layers;
    drop(view);
    component.input.visual.update(|window, _| window.remove_window());
    component.app.cx.run_until_parked();
    assert!(stack.upgrade().is_none());
    assert!(answers.borrow().is_empty(), "{:?}", answers.borrow());
    component.app.finish();
}

#[gpui::test]
async fn layer_tree_holds_what_the_view_sets(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    open_sheet(&mut stage, sheet_content);
    let sheet = stage.node("Dialog", "Set up").expect("the sheet is in the tree");
    assert!(!takes_clicks(&sheet), "{sheet}");
    let off = stage.node("Button", "Off").expect("the button is in the tree");
    assert!(!takes_clicks(&off), "{off}");
    let close = stage.node("Button", "Close").expect("the button is in the tree");
    assert!(takes_clicks(&close), "{close}");
    stage.finish();
}

/// A sheet's content that reads a store of its window and the window's scheme.
struct EnvironmentProbe {
    store: Entity<SharedString>,
    focus: FocusHandle,
}

impl Render for EnvironmentProbe {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let words = format!("{} {:?}", self.store.read(cx), window.appearance());
        div().id("probe").track_focus(&self.focus).role(Role::Label).aria_label(words)
    }
}

#[gpui::test]
async fn layer_reads_the_environment(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let store = stage.layers.component.app.cx.new(|_| SharedString::from("rip.log"));
    let read = store.clone();
    open_sheet(&mut stage, move |_, cx| {
        let focus = cx.focus_handle();
        let probe = cx.new(|_| EnvironmentProbe { store: read, focus: focus.clone() });
        (probe.into(), focus)
    });
    let scheme = stage.layers.component.input.visual.update(|window, _| window.appearance());
    assert!(stage.node("Label", &format!("rip.log {scheme:?}")).is_some());

    store.update(&mut stage.layers.component.app.cx, |name, cx| {
        *name = "cover.jpg".into();
        cx.notify();
    });
    stage.settle();
    assert!(stage.node("Label", &format!("cover.jpg {scheme:?}")).is_some());
    stage.finish();
}

#[gpui::test]
async fn paste_reaches_the_layer(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let field = Rc::new(std::cell::RefCell::new(None));
    let held = field.clone();
    open_sheet(&mut stage, move |window, cx| {
        let entity = search_field(window, cx);
        *held.borrow_mut() = Some(entity.clone());
        let focus = entity.read(cx).editor().read(cx).focus_handle(cx);
        (entity.into(), focus)
    });
    stage
        .layers
        .component
        .app
        .cx
        .write_to_clipboard(ClipboardItem::new_string("Low Tide Hours".into()));
    stage.keys("ctrl-v");
    let field = field.borrow().clone().expect("the sheet has its field");
    let text =
        stage.layers.component.app.cx.read(|cx| field.read(cx).editor().read(cx).text().to_owned());
    assert_eq!(text, "Low Tide Hours");
    stage.finish();
}

#[gpui::test]
async fn system_sheet(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    open_sheet(&mut stage, sheet_content);
    for _ in 0..4 {
        stage.keys("tab");
        stage.layers.component.input.press_space();
        stage.settle();
    }
    assert!(stage.answers().is_empty(), "Tab never leaves the sheet for the window behind");
    stage.finish();
}
