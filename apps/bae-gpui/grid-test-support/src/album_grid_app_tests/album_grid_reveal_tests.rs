//! A reveal puts the album's card on top, and for a track puts its row in
//! view and flashes it.

use bae_gpui_bae_kit_services::AlbumCard;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, TestAppContext};

use crate::{
    grid_fixture::{reveal_budget, Albums, GridFixture},
    grid_window::HEIGHT,
};

/// A library long enough that its later albums are far below the view, whose
/// details list thirty tracks.
async fn long_list() -> GridFixture {
    let fixture = GridFixture::open(Albums::flat(60)).await;
    fixture.list_tracks(30);
    fixture
}

#[gpui::test]
async fn far_track_scrolled_into_view(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    fixture.within(reveal_budget(), |fixture| fixture.reveal("album-45", Some(28)));
    assert_eq!(fixture.open_album(), Some("album-45".into()));
    assert_eq!(fixture.flashed(), ["album-45-track-28"]);
    assert!(fixture.shows_whole("album-45-track-28"));
    // A row near the list's end stops the scroll at the end.
    fixture.reveal("album-60", Some(29));
    assert_eq!(fixture.flashed(), ["album-60-track-29"]);
    let (offset, content_height) = fixture.scroll_place();
    assert_eq!(offset, content_height - f64::from(HEIGHT));
    // A row near its start stops it at the start.
    fixture.reveal("album-1", Some(0));
    assert_eq!(fixture.flashed(), ["album-1-track-0"]);
    assert_eq!(fixture.scroll_place().0, 0.);
    fixture.finish();
}

#[gpui::test]
async fn grouped_track_scrolled_into_view(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[20, 20, 20])).await;
    fixture.list_tracks(30);
    fixture.group_by_artist();
    let reads = fixture.line.arguments("subscribe_album_place").len();
    fixture.reveal("album-45", Some(28));
    // The reveal asks for the album's card in no artist's group.
    let first = &fixture.line.arguments("subscribe_album_place")[reads];
    let card = AlbumCard { album_id: "album-45".into(), section_id: None };
    assert!(first.ends_with(&format!(", {card:?}")), "{first}");
    assert_eq!(fixture.flashed(), ["album-45-track-28"]);
    assert!(fixture.shows_whole("album-45-track-28"));
    fixture.finish();
}

#[gpui::test]
async fn track_in_view_flashed_in_place(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    fixture.click("album-card-album-1-");
    let card = fixture.top_of("album-card-album-1-");
    fixture.reveal("album-1", Some(0));
    assert_eq!(fixture.flashed(), ["album-1-track-0"]);
    assert_eq!(fixture.top_of("album-card-album-1-"), card);
    // A row that ends at the view's bottom shows whole, and stays too.
    let bottom = fixture.bounds("album-1-track-20").expect("the detail lists it").bottom();
    fixture.scroll(f32::from(bottom) - HEIGHT);
    let bottom = fixture.bounds("album-1-track-20").expect("the detail lists it").bottom();
    assert_eq!(bottom, px(HEIGHT));
    let offset = fixture.offset();
    fixture.reveal("album-1", Some(20));
    assert_eq!(fixture.flashed(), ["album-1-track-20"]);
    assert_eq!(fixture.offset(), offset);
    fixture.finish();
}

#[gpui::test]
async fn open_album_track_scrolled_into_view(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    fixture.click("album-card-album-1-");
    assert!(!fixture.shows_whole("album-1-track-20"));
    fixture.reveal("album-1", Some(20));
    assert_eq!(fixture.flashed(), ["album-1-track-20"]);
    assert_row_in_the_middle(&mut fixture, "album-1-track-20");
    // A row above the view comes to its middle too.
    assert!(fixture.bounds("album-1-track-5").expect("the detail lists it").bottom() < px(0.));
    fixture.reveal("album-1", Some(5));
    assert_eq!(fixture.flashed(), ["album-1-track-5"]);
    assert_row_in_the_middle(&mut fixture, "album-1-track-5");
    fixture.finish();
}

/// Check that the middle of `row` is at the middle of the view.
#[track_caller]
fn assert_row_in_the_middle(fixture: &mut GridFixture, row: &'static str) {
    let middle = fixture.bounds(row).expect("the detail lists it").center().y;
    assert!((f32::from(middle) - HEIGHT / 2.).abs() < 0.5, "{row} has its middle at {middle:?}");
}

#[gpui::test]
async fn a_reveal_waits_for_a_row_the_detail_no_longer_lists(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    fixture.click("album-card-album-1-");
    fixture.detail_lists("album-1", 10);
    fixture.within(reveal_budget(), |fixture| fixture.reveal("album-1", Some(20)));
    assert_eq!(fixture.flashed(), [""; 0]);
    fixture.detail_lists("album-1", 30);
    assert_eq!(fixture.flashed(), ["album-1-track-20"]);
    assert!(fixture.shows_whole("album-1-track-20"));
    fixture.finish();
}

#[gpui::test]
async fn a_reveal_keeps_the_rows_still_until_the_moved_rows_are_drawn(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(200)).await;
    let first_row = fixture.top_of("album-card-album-1-");
    fixture.click("album-card-album-2-");
    // A write moves the album far down, and core places it before the list
    // reads its rows.
    let mut moved = Albums::flat(200);
    let album = moved.flat.remove(1);
    moved.flat.insert(150, album);
    let start = fixture.offset();
    fixture.change_place_first(moved, |fixture| {
        let budget = WorkBudget::discrete("Reveal the moved album")
            .allow_draws(2, "the reveal's draw and the draw of the scroll it sets");
        fixture.within(budget, |fixture| fixture.reveal_before_answers("album-2"));
        // The grid scrolls in the draw that has the moved card, and not before.
        let scrolled = fixture.offset() != start;
        assert!(!scrolled || fixture.bounds("album-card-album-2-").is_some());
    });
    assert_ne!(fixture.offset(), start);
    assert_eq!(fixture.top_of("album-card-album-2-"), first_row);
    fixture.finish();
}

#[gpui::test]
async fn reveal_waits_for_row(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    fixture.hold_details();
    fixture.reveal("album-45", Some(28));
    assert_eq!(fixture.flashed(), [""; 0]);
    fixture.read_detail("album-45");
    assert_eq!(fixture.flashed(), ["album-45-track-28"]);
    assert!(fixture.shows_whole("album-45-track-28"));
    fixture.finish();
}

#[gpui::test]
async fn closing_album_ends_reveal(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.list_tracks(30);
    fixture.hold_details();
    fixture.reveal("album-1", Some(20));
    fixture.click("album-card-album-1-");
    assert_eq!(fixture.open_album(), None);
    fixture.click("album-card-album-1-");
    fixture.read_detail("album-1");
    assert!(fixture.bounds("album-1-track-0").is_some(), "the album shows no rows");
    assert_eq!(fixture.flashed(), [""; 0]);
    fixture.finish();
}

#[gpui::test]
async fn a_scroll_ends_the_reveal(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    fixture.hold_details();
    fixture.reveal("album-45", Some(28));
    fixture.scroll(10.);
    fixture.read_detail("album-45");
    assert_eq!(fixture.flashed(), [""; 0]);
    fixture.finish();
}

#[gpui::test]
async fn album_alone_flashes_nothing(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    let top = fixture.top_of("album-card-album-1-");
    fixture.reveal("album-45", None);
    assert_eq!(fixture.open_album(), Some("album-45".into()));
    assert_eq!(fixture.top_of("album-card-album-45-"), top);
    assert_eq!(fixture.flashed(), [""; 0]);
    fixture.finish();
}

#[gpui::test]
async fn repeat_reveal_flashes_again(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    fixture.reveal("album-45", Some(3));
    fixture.reveal("album-45", Some(3));
    assert_eq!(fixture.flashed(), ["album-45-track-3", "album-45-track-3"]);
    assert!(fixture.shows_whole("album-45-track-3"));
    fixture.finish();
}

#[gpui::test]
async fn album_with_no_card_ends_reveal(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    let offset = fixture.offset();
    fixture.reveal("album-99", Some(3));
    assert_eq!(fixture.offset(), offset);
    assert_eq!(fixture.open_album(), None);
    assert_eq!(fixture.flashed(), [""; 0]);
    fixture.finish();
}

#[gpui::test]
async fn the_flash_waits_for_the_opening_to_rest(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    fixture.allow_motion();
    fixture.reveal_to_first_draw("album-1", Some(20));
    assert_eq!(fixture.flashed(), [""; 0]);
    fixture.motion_frames(&[]);
    assert_eq!(fixture.flashed(), ["album-1-track-20"]);
    assert!(fixture.shows_whole("album-1-track-20"));
    fixture.finish();
}

#[gpui::test]
async fn the_opening_detail_brings_the_last_card_to_the_top(_cx: &mut TestAppContext) {
    let mut fixture = long_list().await;
    let top = fixture.top_of("album-card-album-1-");
    fixture.hold_details();
    fixture.reveal("album-60", None);
    assert!(fixture.top_of("album-card-album-60-") > top);
    fixture.read_detail("album-60");
    assert_eq!(fixture.top_of("album-card-album-60-"), top);
    fixture.finish();
}
