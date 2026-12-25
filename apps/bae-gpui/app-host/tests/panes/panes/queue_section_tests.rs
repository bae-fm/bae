//! The headings of the side pane's lists.

use std::rc::Rc;

use bae_gpui_bae_kit::BridgeQueueLane;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_playback_panes::{GpuiQueueSection, QueueClear, QueueSectionKind, QueueShuffle};
use gpui::{
    div, px, size, App, AppContext, Context, Div, IntoElement, ParentElement, Render, SharedString,
    Styled, TestAppContext, Window,
};

use crate::{
    painted_scene::{Painter, SCALE},
    stage::{close, stage, theme},
    test_strings::{english, strings_in},
    FakeApp,
};

#[gpui::test]
async fn lane_headings_offer_clear_and_shuffle(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut window = stage(&app, |_, cx| {
        div()
            .flex()
            .flex_col()
            .child(lane("Up next", BridgeQueueLane::Manual, false, cx))
            .child(lane("Playing from", BridgeQueueLane::Context, true, cx))
            .child(section("Today", QueueSectionKind::Day { menu: None }, cx))
            .into_any_element()
    })
    .await;

    window.activate_accessibility();
    app.cx.run_until_parked();
    let buttons = window
        .read_in_order()
        .iter()
        .filter(|node| node["aria"]["role"] == "Button")
        .map(|node| node["aria"]["label"].as_str().expect("a button has a name").to_owned())
        .collect::<Vec<_>>();
    assert_eq!(buttons, ["Clear up next", "Clear playing from", "Shuffle"]);
    close(window);
    app.finish();
}

/// A heading with nothing at its end, in Arabic.
struct ArabicHeading;

impl Render for ArabicHeading {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let kind = QueueSectionKind::Lane { clear: None, shuffle: None };
        let title = SharedString::from("Today");
        GpuiQueueSection { title, kind, theme: theme() }.element(&strings_in("ar"), cx)
    }
}

#[gpui::test]
fn a_right_to_left_title_ends_the_heading_at_the_right(_cx: &mut TestAppContext) {
    let width = px(400.);
    let painted = Painter::new().paint_sized(size(width, px(80.)), |_, cx| {
        strings_in("ar").set_layout_direction(cx);
        cx.new(|_| ArabicHeading)
    });
    assert!(!painted.sprites.is_empty(), "the heading paints its title");
    let middle = width.as_f32() * SCALE / 2.;
    assert!(painted.sprites.iter().all(|glyph| glyph.bounds.origin.x.as_f32() > middle));
}

/// A lane's heading over rows it can clear.
fn lane(title: &str, lane: BridgeQueueLane, shuffles: bool, cx: &App) -> Div {
    let (clear_focus, shuffle_focus) = (cx.focus_handle(), cx.focus_handle());
    let kind = QueueSectionKind::Lane {
        clear: Some(QueueClear { lane, focus: &clear_focus, clear: Rc::new(|_, _| ()) }),
        shuffle: shuffles.then(|| QueueShuffle {
            on: false,
            focus: &shuffle_focus,
            set: Rc::new(|_, _, _| ()),
        }),
    };
    section(title, kind, cx)
}

fn section(title: &str, kind: QueueSectionKind<'_>, cx: &App) -> Div {
    let title = SharedString::from(title.to_owned());
    GpuiQueueSection { title, kind, theme: theme() }.element(&english(), cx)
}
