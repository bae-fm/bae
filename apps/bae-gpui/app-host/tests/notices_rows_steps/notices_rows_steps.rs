mod codes;
mod display_error;
mod rows_links;
mod side_pause;
mod sides;

use std::rc::Rc;

use bae_gpui_bae_kit::bridge_words::{DisplayError, StatusTone};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_alert, error_details_opener, focus,
    view_work_counter::ViewWorkCounter, GpuiErrorDetailsText, GpuiMenuItem, GpuiNotice,
    NoticeAction, NoticeDetails, NoticeDismiss, NoticeHeading, NoticeLook, NoticeOpening,
    NoticeRow, Presentations, WindowAction,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_services::web_links::{open_website, WebLinkError};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, Entity, InteractiveElement, IntoElement, ParentElement, SharedString, Styled,
    TestAppContext,
};

use crate::{
    stage::{close, stacked, stage, theme, Asked},
    test_strings::english,
    FakeApp,
};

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
        let control = Control::new(
            "pick",
            "Pick another release…",
            &focus::kept_focus("pick-focus", window, cx),
        );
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
        let retry =
            Control::new("sync-retry", "Retry", &focus::kept_focus("retry-focus", window, cx));
        buttons.action = Some(NoticeAction::new(retry, drawn.press("retry")));
        buttons.details = Some(NoticeDetails {
            opening: NoticeOpening::Button,
            focus: focus::kept_focus("details-focus", window, cx),
            tab_stop: true,
            open: Rc::new(drawn.press("details")),
        });
        let line = NoticeHeading::Line(SharedString::from("Could not close the library"));
        let dismiss = NoticeDismiss {
            focus: focus::kept_focus("dismiss-focus", window, cx),
            press: Rc::new(drawn.press("dismiss")),
        };
        let look = NoticeLook::Quiet(NoticeRow { dismiss: Some(dismiss), ..Default::default() });
        let mut row = GpuiNotice::new("close", line, StatusTone::Danger, look);
        row.details = Some(NoticeDetails {
            opening: NoticeOpening::Row,
            focus: focus::kept_focus("row-focus", window, cx),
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
        let control =
            Control::new("view", "View in library", &focus::kept_focus("view-focus", window, cx));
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
        GpuiErrorDetailsText::from_failure(&line, &line.line).is_none(),
        "a failure its own line states whole has nothing to open"
    );
    let titled: SharedString = "Key not checked".into();
    let causes = GpuiErrorDetailsText::from_failure(&line, &titled)
        .expect("a titled notice leaves the line to Details");
    let request = error_details_alert(causes, titled, Some("Your key is saved.".into()), &strings);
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

/// What the Details of a failure of the line "Signed out" does under advice that says the line.
fn details_after_the_advice(
    detail: Option<&str>,
    stack: &Entity<Presentations>,
    app: &mut FakeApp,
) -> Option<WindowAction> {
    let shown = DisplayError {
        detail: detail.map(str::to_owned),
        ..DisplayError::new("Signed out".into())
    };
    let strings = app.cx.update(|cx| english().into_entity(cx));
    let advice = Some("Signed out".into());
    error_details_opener(&shown, "Could not reset".into(), advice, stack.downgrade(), &strings)
}

#[gpui::test]
async fn advice_says_the_line(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (mut window, stack) = stacked(&app, |_, _, _| div().into_any_element()).await;
    let open =
        details_after_the_advice(Some("refused"), &stack, &mut app).expect("the detail is a cause");
    window.visual.update(|window, cx| open(window, cx));
    app.cx.run_until_parked();

    let painted = window.painted_words();
    let said = painted.iter().filter(|words| words.replace('\u{a0}', " ") == "Signed out");
    assert_eq!(said.count(), 1, "{painted:?}");
    window.click("alert-copy");
    let copied = app.cx.update(|cx| cx.read_from_clipboard()).and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("refused"));
    close(window);
    app.finish();
}

#[gpui::test]
async fn advice_says_the_line_without_detail(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (window, stack) = stacked(&app, |_, _, _| div().into_any_element()).await;
    assert!(details_after_the_advice(None, &stack, &mut app).is_none());
    close(window);
    app.finish();
}
