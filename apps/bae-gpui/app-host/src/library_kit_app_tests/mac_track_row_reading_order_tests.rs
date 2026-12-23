use bae_gpui_bae_kit::{BridgeCreditLine, BridgeCreditedName};
use bae_gpui_fake_core::FakeBridgeHost;
use gpui::{div, px, IntoElement, ParentElement, Styled, TestAppContext};

use super::{album_row, read_in_order, track, Asked};
use crate::{
    notices_rows_steps::{close, stage},
    FakeApp,
};

#[gpui::test]
async fn compilation_row(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut track = track("Low Tide Hours", "4", None);
    track.display_artist = Some(BridgeCreditLine {
        names: vec![BridgeCreditedName { name: "Mara Quill".into(), join: None, link: None }],
    });
    let asked = Asked::default();
    let mut window = stage(&app, move |window, cx| {
        let row = album_row("row", &track, false, &asked, window, cx);
        div().w(px(840.)).h(px(52.)).child(row).into_any_element()
    })
    .await;

    window.activate_accessibility();
    app.cx.run_until_parked();
    let read = read_in_order(&window.tree());
    let group = read.iter().position(|node| node["role"] == "Group").expect("the row is a group");
    let words = read[group + 1..]
        .iter()
        .filter_map(|node| node["value"].as_str().or_else(|| node["label"].as_str()))
        .collect::<Vec<_>>();
    assert_eq!(words, ["4", "Low Tide Hours", "Mara Quill", "5:03"]);
    close(window);
    app.finish();
}
