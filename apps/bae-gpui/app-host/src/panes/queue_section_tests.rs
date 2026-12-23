//! The headings of the side pane's lists.

use std::rc::Rc;

use bae_gpui_bae_kit::BridgeQueueLane;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_playback_panes::{GpuiQueueSection, QueueClear, QueueSectionKind, QueueShuffle};
use gpui::{div, App, Div, IntoElement, ParentElement, SharedString, Styled, TestAppContext};

use crate::{
    stage::{close, stage, theme},
    test_strings::english,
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
    let title = Some(SharedString::from(title.to_owned()));
    GpuiQueueSection { title, kind, theme: theme() }.element(&english(), cx)
}
