//! Which side a notice's Details, an error's Copy button and a pane's buttons stand at.

use bae_gpui_bae_kit::{
    bridge_words::StatusTone, text, text_direction::TextDirection, theme::ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    focus, GpuiErrorDetails, GpuiNotice, NoticeButtons, NoticeDetails, NoticeHeading, NoticeLook,
    NoticeOpening, NoticeRow,
};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_test_support::test_strings::strings_in;
use gpui::{
    div, px, Bounds, InteractiveElement, IntoElement, ParentElement, Pixels, Styled, TestAppContext,
};

use super::{close, stage, theme};
use crate::FakeApp;

/// The box of the painted words `words`.
fn painted(window: &mut bae_gpui_app_test_support::HarnessWindow, words: &str) -> Bounds<Pixels> {
    let painted = window.painted_texts();
    let found = painted.iter().find(|(text, _)| text == words);
    found.unwrap_or_else(|| panic!("the window shows no {words}: {painted:?}")).1
}

/// A notice with Details under its words, and the boxes of its words and of Details' label.
async fn words_and_details(language: &'static str) -> [Bounds<Pixels>; 2] {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.cx.update(|cx| strings_in(language).set_layout_direction(cx));
    let strings = strings_in(language);
    let mut window = stage(&app, move |window, cx| {
        let look =
            NoticeLook::Filled(NoticeRow { buttons: NoticeButtons::Below, ..Default::default() });
        let line = NoticeHeading::Line("Mara Quill אבגד".into());
        let mut notice = GpuiNotice::new("sync", line, StatusTone::Danger, look);
        notice.details = Some(NoticeDetails {
            opening: NoticeOpening::Button,
            focus: focus::kept_focus("details-focus", window, cx),
            tab_stop: true,
            open: std::rc::Rc::new(|_, _| ()),
        });
        div().w(px(600.)).child(notice.element(theme(), &strings, cx)).into_any_element()
    })
    .await;
    let words = painted(&mut window, "Mara Quill אבגד");
    let details = painted(&mut window, &text!(strings_in(language), Localizable, "Details"));
    close(window);
    app.finish();
    [words, details]
}

#[gpui::test]
async fn details_line_up_with_a_notices_words_in_hebrew(_cx: &mut TestAppContext) {
    let [words, details] = words_and_details("he").await;
    assert_eq!(details.right(), words.right(), "{words:?} {details:?}");
}

#[gpui::test]
async fn details_line_up_with_a_notices_words_in_english(_cx: &mut TestAppContext) {
    let [words, details] = words_and_details("en-US").await;
    assert_eq!(details.left(), words.left(), "{words:?} {details:?}");
}

/// The boxes of an error's causes, of their Copy button and of their words.
async fn causes_copy_and_words(language: &'static str) -> [Bounds<Pixels>; 3] {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.cx.update(|cx| strings_in(language).set_layout_direction(cx));
    let mut window = stage(&app, move |window, cx| {
        let details = GpuiErrorDetails::new(
            "אבגד".into(),
            None,
            "Copy details".into(),
            focus::kept_focus("copy-focus", window, cx),
            TextDirection::translated(&strings_in(language)),
        );
        div().w(px(220.)).child(details.element(theme(), true, cx)).into_any_element()
    })
    .await;
    let causes = window.visual.debug_bounds("alert-causes").expect("the causes are drawn");
    let copy = window.visual.debug_bounds("alert-copy").expect("the causes have Copy");
    let words = painted(&mut window, "אבגד");
    close(window);
    app.finish();
    [causes, copy, words]
}

/// The room beside the words for the button, and the words' inset on their other side.
fn copy_room_and_inset() -> [Pixels; 2] {
    [ThemeSpace::SECTION + ThemeSpace::COMPACT, ThemeSpace::RELATED + ThemeSpace::LINE]
}

#[gpui::test]
async fn the_copy_button_is_at_the_left_of_an_errors_details_in_hebrew(_cx: &mut TestAppContext) {
    let [causes, copy, words] = causes_copy_and_words("he").await;
    let [room, inset] = copy_room_and_inset();
    assert_eq!(copy.left() - causes.left(), ThemeSpace::RELATED, "{causes:?} {copy:?}");
    assert_eq!(words.left() - causes.left(), room, "{causes:?} {words:?}");
    assert_eq!(causes.right() - words.right(), inset, "{causes:?} {words:?}");
}

#[gpui::test]
async fn the_copy_button_is_at_the_right_of_an_errors_details_in_english(_cx: &mut TestAppContext) {
    let [causes, copy, words] = causes_copy_and_words("en-US").await;
    let [room, inset] = copy_room_and_inset();
    assert_eq!(causes.right() - copy.right(), ThemeSpace::RELATED, "{causes:?} {copy:?}");
    assert_eq!(causes.right() - words.right(), room, "{causes:?} {words:?}");
    assert_eq!(words.left() - causes.left(), inset, "{causes:?} {words:?}");
}

/// How far right of a pane's middle its one button stands, under the pane's description.
async fn pane_button_offset(language: &'static str) -> Pixels {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.cx.update(|cx| strings_in(language).set_layout_direction(cx));
    let mut window = stage(&app, move |_, cx| {
        let pane = GpuiContentUnavailable {
            title: "Mara Quill".into(),
            description: Some("אבגד".into()),
            actions: vec![div()
                .debug_selector(|| "action".into())
                .w(px(80.))
                .h(px(20.))
                .into_any_element()],
        };
        div()
            .debug_selector(|| "pane".into())
            .w(px(400.))
            .h(px(300.))
            .flex()
            .flex_col()
            .child(pane.element(theme(), cx))
            .into_any_element()
    })
    .await;
    let [pane, action] =
        ["pane", "action"].map(|id| window.visual.debug_bounds(id).expect("the pane is drawn"));
    close(window);
    app.finish();
    action.center().x - pane.center().x
}

/// Half of the inset before a pane's buttons, which moves their middle off the pane's.
fn half_inset() -> Pixels {
    (ThemeSpace::FIELD_INSET + ThemeSpace::HAIRLINE) / 2.
}

/// Whether `offset` is `wanted`, as near as the window's whole pixels place a box.
fn assert_offset(offset: Pixels, wanted: Pixels) {
    assert!((offset - wanted).abs() <= px(0.5), "{offset:?} {wanted:?}");
}

#[gpui::test]
async fn a_panes_buttons_are_inset_from_the_right_in_hebrew(_cx: &mut TestAppContext) {
    assert_offset(pane_button_offset("he").await, -half_inset());
}

#[gpui::test]
async fn a_panes_buttons_are_inset_from_the_left_in_english(_cx: &mut TestAppContext) {
    assert_offset(pane_button_offset("en-US").await, half_inset());
}
