use bae_gpui_bae_kit::{BridgeCurrentTrackState, BridgeTrackRating};
use bae_gpui_fake_core::FakeBridgeHost;
use gpui::{div, px, IntoElement, ParentElement, Styled, TestAppContext};

use super::{album_row, read_in_order, track, Asked};
use crate::{
    notices_rows_steps::{close, stage},
    FakeApp,
};

/// The playing glyph names itself, since nothing else says it.
#[gpui::test]
async fn playing_glyph(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut track = track("Harbor Lights", "1", Some(BridgeCurrentTrackState::Playing));
    track.rating = BridgeTrackRating::Stars { mine: None };
    let asked = Asked::default();
    let mut window = stage(&app, move |window, cx| {
        let row = album_row("row", &track, false, &asked, window, cx);
        div().w(px(840.)).h(px(40.)).child(row).into_any_element()
    })
    .await;

    window.activate_accessibility();
    app.cx.run_until_parked();
    let images = read_in_order(&window.tree())
        .into_iter()
        .filter(|node| node["role"] == "Image")
        .map(|node| node["label"].clone())
        .collect::<Vec<_>>();
    assert_eq!(images, ["Now playing"]);
    close(window);
    app.finish();
}
