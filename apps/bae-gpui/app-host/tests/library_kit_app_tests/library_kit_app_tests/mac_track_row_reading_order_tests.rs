use bae_gpui_album_tracks::{GpuiTrackRow, TrackRowLift, TrackRowListed};
use bae_gpui_bae_kit::{
    BridgeCreditLine, BridgeCreditedName, BridgeDurationClock, BridgeListedTrack,
    BridgeTrackDisplay, BridgeTrackRating,
};
use bae_gpui_fake_core::FakeBridgeHost;
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, TestAppContext, Window};

use super::{album_row, no_saves, theme, track, Asked};
use crate::{
    stage::{close, stage},
    test_strings::english,
    FakeApp,
};

#[gpui::test]
async fn compilation_row(_cx: &mut TestAppContext) {
    let mut track = track("Low Tide Hours", "4", None);
    track.display_artist = Some(BridgeCreditLine {
        names: vec![BridgeCreditedName { name: "Mara Quill".into(), join: None, link: None }],
    });
    let asked = Asked::default();
    let words =
        words(52., move |window, cx| album_row("row", &track, false, &asked, window, cx)).await;
    assert_eq!(words, ["4", "Low Tide Hours", "Mara Quill", "5:03"]);
}

#[gpui::test]
async fn listed_row_with_no_credits(_cx: &mut TestAppContext) {
    let track = BridgeListedTrack {
        track_id: "track".into(),
        display: BridgeTrackDisplay {
            title: "Track Title 1".into(),
            artist_line: None,
            album_id: "album".into(),
            release_id: "release".into(),
            album_title: "Album Title A".into(),
            cover_image: None,
        },
        duration_clock: BridgeDurationClock::of_length(210_000),
        duration_ms: 210_000,
        rating: BridgeTrackRating::Hidden,
    };
    let words = words(70., move |window, cx| listed_row(&track, window, cx)).await;
    assert_eq!(words, ["Track Title 1", "Album Title A", "3:30"]);
}

/// A row of a list other than the album page, showing `track`.
fn listed_row(track: &BridgeListedTrack, window: &mut Window, cx: &mut App) -> AnyElement {
    let listed =
        TrackRowListed { who: None, lift: TrackRowLift::Resting, bleed: false, remove: None };
    let strings = english();
    let saves = no_saves(cx);
    GpuiTrackRow::listed("row", track, None, listed, &saves, &strings).element(
        theme(),
        &strings,
        |_, style, _, cx| style.face(None, None, cx),
        |_, _, _| unreachable!("the row names no one"),
        window,
        cx,
    )
}

/// The words of the row `draw` makes, 840 points wide and `height` tall, in the
/// order a screen reader reads them.
async fn words(
    height: f32,
    draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> Vec<String> {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut window = stage(&app, move |window, cx| {
        div().w(px(840.)).h(px(height)).child(draw(window, cx)).into_any_element()
    })
    .await;

    window.activate_accessibility();
    app.cx.run_until_parked();
    let read = window.read_aria();
    let group = read.iter().position(|node| node["role"] == "Group").expect("the row is a group");
    let words = read[group + 1..]
        .iter()
        .filter_map(|node| node["value"].as_str().or_else(|| node["label"].as_str()))
        .map(str::to_string)
        .collect::<Vec<_>>();
    close(window);
    app.finish();
    words
}
