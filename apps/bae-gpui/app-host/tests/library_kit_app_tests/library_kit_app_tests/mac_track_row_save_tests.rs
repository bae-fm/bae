use std::{rc::Rc, time::Duration};

use bae_gpui_album_tracks::{
    GpuiTrackRow, TrackLeadActions, TrackRowLift, TrackRowListed, TrackSaves,
};
use bae_gpui_app_host::painted_scene::{Painted, Painter};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::{GpuiThemeColor, GpuiWindowTheme},
    BridgeDurationClock, BridgeListedTrack, BridgeSearchResults, BridgeTrackDisplay,
    BridgeTrackRating, BridgeTrackRow, ShareChange,
};
use bae_gpui_bae_kit_store::LatestStream;
use bae_gpui_bae_kit_views::focus;
use bae_gpui_fake_core::{FakeBridgeHost, FakeStream, OwedAnswers};
use gpui::{
    div, point, px, size, AppContext, Background, Context, IntoElement, ParentElement, Render,
    Styled, TestAppContext, Window,
};

use super::{track, Asked};
use crate::{
    stage::{close, stage, theme},
    test_strings::english,
    FakeApp,
};

/// The track "track", of 3:30.
fn listed_track() -> BridgeListedTrack {
    BridgeListedTrack {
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
    }
}

/// A listed row of the track "track", which follows `saves`.
struct SavingRow {
    saves: TrackSaves,
}

impl Render for SavingRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let track = listed_track();
        let listed =
            TrackRowListed { who: None, lift: TrackRowLift::Resting, bleed: false, remove: None };
        let strings = english();
        let row = GpuiTrackRow::listed("row", &track, None, listed, &self.saves, &strings).element(
            theme(),
            &strings,
            |_, style, _, cx| style.face(None, None, cx),
            |_, _, _| unreachable!("the row names no one"),
            window,
            cx,
        );
        div().w(px(360.)).h(px(52.)).child(row)
    }
}

/// A row that first draws while its track's save runs shows the share the save has got to: a
/// quarter of the ring, clockwise from the top.
#[test]
fn a_row_that_appears_during_a_save_shows_its_share() {
    let mut painter = Painter::new();
    let line = OwedAnswers::default();
    let shares = LatestStream::default();
    let source = FakeStream::new(&line, "feed_track_save_shares");
    let _feed =
        painter.cx.update(|cx| shares.fed_shares(source.clone(), |error, _| panic!("{error}"), cx));
    source.owe(Ok(vec![ShareChange { key: b"track".to_vec(), value: Some(0.25) }]));
    painter.cx.run_until_parked();
    assert!(line.hand_on_next(), "the share is handed on");
    painter.cx.run_until_parked();

    let painted = painter.paint(|_, cx| {
        let theme = GpuiWindowTheme::fixed(theme(), cx);
        cx.new(|_| SavingRow { saves: TrackSaves { shares: shares.clone(), theme } })
    });

    let ring = painted
        .paths
        .iter()
        .find(|path| path.color == Background::from(theme().color(GpuiThemeColor::HAIRLINE)))
        .expect("the row paints the ring's track");
    let center = ring.bounds.center();
    let radius = ring.bounds.size.width.as_f32() / 2.;
    let ends: Vec<_> = painted
        .paths
        .iter()
        .filter(|path| path.color == Background::from(theme().accent()))
        .flat_map(|path| &path.curve_ends)
        .map(|end| point(end.x - center.x.as_f32(), end.y - center.y.as_f32()))
        .collect();
    // The stroke's round ends reach half its width past the share's, 1.75 device pixels, and
    // half a pixel is the renderer's rounding.
    let (past, edge) = (2.25, 0.5);
    assert!(
        ends.iter().all(|end| end.x >= -past && end.y <= past),
        "a quarter stays in the upper right: {ends:?}"
    );
    assert!(
        ends.iter().any(|end| (end.x - radius).abs() <= edge && end.y.abs() <= edge),
        "a quarter ends at the right edge: {ends:?} of radius {radius}"
    );
}

/// A row on screen shows the ring in place of its length while its track's save runs, and the
/// length again once the save ends.
#[test]
fn a_row_on_screen_shows_the_ring_while_its_track_is_saved() {
    let mut painter = Painter::new();
    let line = OwedAnswers::default();
    let shares = LatestStream::default();
    let source = FakeStream::new(&line, "feed_track_save_shares");
    let _feed =
        painter.cx.update(|cx| shares.fed_shares(source.clone(), |error, _| panic!("{error}"), cx));
    let window = painter.open(size(px(400.), px(300.)), |_, cx| {
        let theme = GpuiWindowTheme::fixed(theme(), cx);
        cx.new(|_| SavingRow { saves: TrackSaves { shares: shares.clone(), theme } })
    });
    let ring = Background::from(theme().color(GpuiThemeColor::HAIRLINE));
    let rings = |painted: &Painted| painted.paths.iter().filter(|path| path.color == ring).count();
    let resting = painter.capture(window);
    assert_eq!(rings(&resting), 0);

    let mut tell = |value: Option<f64>| {
        source.owe(Ok(vec![ShareChange { key: b"track".to_vec(), value }]));
        painter.cx.run_until_parked();
        assert!(line.hand_on_next(), "the share is handed on");
        painter.capture(window)
    };
    let saving = tell(Some(0.25));
    assert_eq!(rings(&saving), 1);
    assert!(saving.sprites.len() < resting.sprites.len(), "the length's words leave");

    assert_eq!(tell(None), resting);
}

/// The words of each node a screen reader reads in `window`, in order.
fn heard(window: &mut HarnessWindow) -> Vec<String> {
    window
        .read_aria()
        .iter()
        .filter_map(|node| node["value"].as_str().or_else(|| node["label"].as_str()))
        .map(str::to_string)
        .collect()
}

/// A screen reader reads an album row's pieces as one group, with *Saving* once in place of the
/// length while the track is saved, and the length again after it.
#[gpui::test]
async fn a_screen_reader_hears_saving_in_place_of_an_album_rows_length(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let line = OwedAnswers::default();
    let shares = LatestStream::default();
    let source = FakeStream::new(&line, "feed_track_save_shares");
    let _feed =
        app.cx.update(|cx| shares.fed_shares(source.clone(), |error, _| panic!("{error}"), cx));
    let theme_entity = app.cx.update(|cx| GpuiWindowTheme::fixed(theme(), cx));
    let saves = TrackSaves { shares: shares.clone(), theme: theme_entity };
    let album_track = track("Track Title 1", "1", None);
    let asked = Asked::default();
    let mut window = stage(&app, move |window, cx| {
        let actions = TrackLeadActions {
            focus: focus::kept_focus("row", window, cx),
            on_play: Rc::new(asked.press("play")),
            on_pause: Rc::new(asked.press("pause")),
            on_resume: Rc::new(asked.press("resume")),
        };
        let strings = english();
        let row = GpuiTrackRow::album("row", &album_track, px(22.), actions, &saves, &strings)
            .album_element(theme(), &strings, window, cx);
        div().w(px(840.)).h(px(52.)).child(row).into_any_element()
    })
    .await;
    window.activate_accessibility();
    app.cx.run_until_parked();
    let resting = ["1", "Track Title 1", "5:03"];
    assert_eq!(heard(&mut window), resting);

    let tell = |value: Option<f64>, window: &mut HarnessWindow| {
        source.owe(Ok(vec![ShareChange { key: b"track-1".to_vec(), value }]));
        app.cx.run_until_parked();
        assert!(line.hand_on_next(), "the share is handed on");
        app.cx.run_until_parked();
        heard(window)
    };
    assert_eq!(tell(Some(0.25), &mut window), ["1", "Track Title 1", "Saving"]);
    assert_eq!(tell(Some(0.5), &mut window), ["1", "Track Title 1", "Saving"]);
    assert_eq!(tell(None, &mut window), resting);
    close(window);
    app.finish();
}

/// A search row reads as one button, whose name says *Saving* once in place of the length while
/// the track is saved, and the length again after it.
#[gpui::test]
async fn a_screen_reader_hears_saving_in_place_of_a_search_rows_length(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    app.window.visual.simulate_keystrokes("/");
    app.window.type_text("t");
    app.cx.executor().advance_clock(Duration::from_millis(300));
    app.cx.run_until_parked();
    let library = app.host.opened_library();
    let mut found = BridgeSearchResults {
        tracks: vec![BridgeTrackRow { track: listed_track(), current: None }],
        found: true,
        ..Default::default()
    };
    found.section_counts.tracks = 1;
    library.search().answer("t", 1, found);
    app.settle().expect("the results show");
    app.window.activate_accessibility();
    app.settle().expect("the window settles");

    // Each word that says the row's length or that its track is saved, anywhere in the window.
    let lengths = |app: &mut FakeApp| {
        let mut words = heard(&mut app.window);
        words.retain(|words| words.contains("3:30") || words.contains("Saving"));
        words
    };
    let resting = ["Track Title 1, Album Title A, 3:30"];
    assert_eq!(lengths(&mut app), resting);

    let tell = |app: &mut FakeApp, value: Option<f64>| {
        let change = ShareChange { key: b"track".to_vec(), value };
        library.desktop().track_save_shares().owe(Ok(vec![change]));
        app.settle().expect("the share arrives");
    };
    tell(&mut app, Some(0.25));
    assert_eq!(lengths(&mut app), ["Track Title 1, Album Title A, Saving"]);
    tell(&mut app, None);
    assert_eq!(lengths(&mut app), resting);
    app.finish();
}
