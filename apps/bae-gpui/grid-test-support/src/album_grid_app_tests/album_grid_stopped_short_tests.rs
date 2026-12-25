//! What the grid keeps on top at a width whose content ends before the scroll reaches the slot
//! it kept, and when the width comes back.

use bae_gpui_bae_kit::BridgeSortDirection;
use gpui::{px, Pixels, TestAppContext};

use crate::{
    grid_fixture::{album, columns_budget, Albums, GridFixture},
    grid_motion_frame::FAR,
    grid_window::{HEIGHT, WIDTH},
};

/// A width of two columns whose cards are smaller than those of the fixture's width.
const NARROW: f32 = 480.;
/// Another width of two columns, a little narrower.
const NARROWER: f32 = 470.;
/// A height at which the end of the list leaves more than half of the row above the last one
/// scrolled past at the fixture's width.
const SHORT: f32 = 460.;
/// A height at which the view is shorter than a card of two columns.
const SHORTER_THAN_A_CARD: f32 = 200.;
/// The only card of the last row of 61 albums in three columns and in two.
const LAST: &str = "album-card-album-61-";
/// The card on top of those 61 albums once the narrow width has stopped the grid short.
const NARROW_TOP: &str = "album-card-album-59-";

/// Whether more than half of the card `id` is scrolled past the grid's top.
fn more_than_half_past(fixture: &mut GridFixture, id: &'static str) -> bool {
    let card = fixture.bounds(id).unwrap_or_else(|| panic!("no control {id}"));
    card.origin.y < -card.size.height / 2.
}

/// Where the person left the grid.
struct Left {
    offset: f64,
    last_top: Pixels,
}

impl Left {
    #[track_caller]
    fn assert_back(&self, fixture: &mut GridFixture) {
        assert_eq!(fixture.scroll_place().0, self.offset);
        assert_eq!(fixture.top_of(LAST), self.last_top);
    }
}

/// A grid scrolled to its end with the last card on top, then made so narrow that the end stops
/// the scroll short of that card's place.
async fn left_at_end() -> (GridFixture, Left) {
    let mut fixture = GridFixture::open(Albums::flat(61)).await;
    fixture.resize(WIDTH, SHORT);
    fixture.scroll(FAR);
    assert!(more_than_half_past(&mut fixture, "album-card-album-58-"), "the last card is on top");
    let left = Left { offset: fixture.scroll_place().0, last_top: fixture.top_of(LAST) };
    fixture.resize(NARROW, SHORT);
    assert!(
        !more_than_half_past(&mut fixture, NARROW_TOP),
        "the last card is not on top at the narrow width"
    );
    (fixture, left)
}

#[gpui::test]
async fn width_that_stops_short_returns(_cx: &mut TestAppContext) {
    let (mut fixture, left) = left_at_end().await;
    fixture.within(columns_budget(), |fixture| fixture.resize(WIDTH, SHORT));
    left.assert_back(&mut fixture);
    fixture.finish();
}

#[gpui::test]
async fn an_unloaded_row_gives_the_place_back(_cx: &mut TestAppContext) {
    let (mut fixture, left) = left_at_end().await;
    fixture.resize_to_first_draw(WIDTH);
    assert_eq!(fixture.scroll_place().0, left.offset);
    fixture.answer_before_any_frame();
    fixture.settle();
    left.assert_back(&mut fixture);
    fixture.finish();
}

#[gpui::test]
async fn scroll_after_a_stop_keeps_its_place(_cx: &mut TestAppContext) {
    const SCROLLED_TO: &str = "album-card-album-53-";
    let (mut fixture, _) = left_at_end().await;
    fixture.scroll(-1000.);
    assert!(!more_than_half_past(&mut fixture, SCROLLED_TO));
    let top = fixture.top_of(SCROLLED_TO);
    fixture.resize(WIDTH, SHORT);
    assert_eq!(fixture.top_of(SCROLLED_TO), top);
    fixture.finish();
}

#[gpui::test]
async fn a_moved_album_comes_back_where_it_is(_cx: &mut TestAppContext) {
    let (mut fixture, left) = left_at_end().await;
    let top = fixture.top_of(NARROW_TOP);
    let mut moved = Albums::flat(61);
    // The first card of the second row of three.
    let last = moved.flat.remove(60);
    moved.flat.insert(3, last);
    fixture.change(moved);
    assert_eq!(fixture.top_of(NARROW_TOP), top);
    fixture.resize(WIDTH, SHORT);
    assert_eq!(fixture.top_of(LAST), left.last_top);
    assert!(fixture.scroll_place().0 < left.offset);
    fixture.finish();
}

#[gpui::test]
async fn an_album_that_left_gives_no_place_back(_cx: &mut TestAppContext) {
    const ON_TOP: &str = "album-card-album-57-";
    let (mut fixture, _) = left_at_end().await;
    fixture.change(Albums::flat(60));
    assert!(!more_than_half_past(&mut fixture, ON_TOP));
    let top = fixture.top_of(ON_TOP);
    fixture.resize(WIDTH, SHORT);
    assert_eq!(fixture.top_of(ON_TOP), top);
    fixture.finish();
}

/// 61 albums with the card on top at the narrow width gone and a new one before the others.
fn the_album_on_top_replaced() -> Albums {
    let mut albums = Albums::flat(61);
    albums.flat.remove(58);
    albums.flat.insert(0, album(100, "Mara Quill"));
    albums
}

mod the_album_on_top_leaving_keeps_the_place {
    use super::*;

    #[gpui::test]
    async fn as_the_window_widens(_cx: &mut TestAppContext) {
        let (mut fixture, left) = left_at_end().await;
        fixture.change(the_album_on_top_replaced());
        fixture.resize(WIDTH, SHORT);
        left.assert_back(&mut fixture);
        fixture.finish();
    }

    #[gpui::test]
    async fn as_the_side_pane_moves(_cx: &mut TestAppContext) {
        let (mut fixture, left) = left_at_end().await;
        fixture.change(the_album_on_top_replaced());
        fixture.set_side_pane_open(true);
        fixture.resize(WIDTH, SHORT);
        left.assert_back(&mut fixture);
        fixture.finish();
    }
}

#[gpui::test]
async fn albums_leaving_the_end_keep_the_place(_cx: &mut TestAppContext) {
    let (mut fixture, left) = left_at_end().await;
    let offset = fixture.scroll_place().0;
    let mut fewer = Albums::flat(61);
    fewer.flat.drain(58..60);
    fixture.change(fewer);
    assert!(fixture.scroll_place().0 < offset);
    fixture.resize(WIDTH, SHORT);
    assert_eq!(fixture.top_of(LAST), left.last_top);
    fixture.finish();
}

#[gpui::test]
async fn a_new_list_forgets_the_place(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(4)).await;
    fixture.resize(NARROW, SHORT);
    fixture.scroll(FAR);
    assert!(fixture.scroll_place().0 > 0.);
    // Four columns, so that the content fits the view.
    fixture.resize(960., SHORT);
    assert_eq!(fixture.scroll_place().0, 0.);
    fixture.ask_to_sort(BridgeSortDirection::Ascending);
    fixture.answer_before_any_frame();
    fixture.settle();
    fixture.resize(NARROW, SHORT);
    assert_eq!(fixture.scroll_place().0, 0.);
    fixture.finish();
}

#[gpui::test]
async fn albums_arriving_at_the_end_leave_the_rows_where_they_are(_cx: &mut TestAppContext) {
    let (mut fixture, left) = left_at_end().await;
    let top = fixture.top_of(NARROW_TOP);
    fixture.change(Albums::flat(67));
    assert_eq!(fixture.top_of(NARROW_TOP), top);
    fixture.resize(WIDTH, SHORT);
    left.assert_back(&mut fixture);
    fixture.finish();
}

#[gpui::test]
async fn albums_arriving_after_others_left_leave_the_rows_where_they_are(_cx: &mut TestAppContext) {
    const ON_TOP: &str = "album-card-album-55-";
    let mut fixture = GridFixture::open(Albums::flat(61)).await;
    fixture.scroll(FAR);
    // Album 58 is on top, and stays in the list without the three after it.
    fixture.change(Albums::flat(58));
    let top = fixture.top_of(ON_TOP);
    fixture.change(Albums::flat(61));
    assert_eq!(fixture.top_of(ON_TOP), top);
    fixture.finish();
}

/// The card of the last album of [`grouped_at_end`].
const LAST_BY_ARTIST: &str = "album-card-album-62-artist-2";

/// A grid grouped by artist at its end, and where its last card stands.
async fn grouped_at_end() -> (GridFixture, Pixels) {
    let mut fixture = GridFixture::open(Albums::grouped(&[1, 61])).await;
    fixture.group_by_artist();
    fixture.resize(WIDTH, SHORT);
    fixture.scroll(FAR);
    let top = fixture.top_of(LAST_BY_ARTIST);
    (fixture, top)
}

/// The first group of [`grouped_at_end`] gains an album, and the grid has its count and groups
/// but not yet its rows, so it waits.
fn gain_an_album_before_the_rows(fixture: &mut GridFixture) {
    let mut more = Albums::grouped(&[1, 61]);
    let arrived = album(63, "artist-1");
    more.flat.insert(1, arrived.clone());
    more.groups[0].1.push(arrived);
    fixture.change_before_the_rows(more);
}

mod a_width_change_while_the_grid_waits_keeps_the_place {
    use super::*;

    #[gpui::test]
    async fn after_an_earlier_width_change(_cx: &mut TestAppContext) {
        let (mut fixture, top) = grouped_at_end().await;
        fixture.resize(NARROW, SHORT);
        assert!(!more_than_half_past(&mut fixture, "album-card-album-60-artist-2"));
        gain_an_album_before_the_rows(&mut fixture);
        fixture.resize_to_first_draw(NARROWER);
        fixture.answer_before_any_frame();
        fixture.settle();
        fixture.resize(WIDTH, SHORT);
        assert_eq!(fixture.top_of(LAST_BY_ARTIST), top);
        fixture.finish();
    }

    #[gpui::test]
    async fn as_the_first_width_change(_cx: &mut TestAppContext) {
        let (mut fixture, top) = grouped_at_end().await;
        gain_an_album_before_the_rows(&mut fixture);
        fixture.resize_to_first_draw(NARROW);
        fixture.answer_before_any_frame();
        fixture.settle();
        fixture.resize(WIDTH, SHORT);
        assert_eq!(fixture.top_of(LAST_BY_ARTIST), top);
        fixture.finish();
    }
}

#[gpui::test]
async fn a_width_change_before_a_new_order_gives_no_place_back(_cx: &mut TestAppContext) {
    const ON_TOP: &str = "album-card-album-3-";
    let mut fixture = GridFixture::open(Albums::flat(61)).await;
    fixture.resize(NARROW, SHORT);
    // The first card stays on top, and the new order lists it last.
    fixture.scroll(40.);
    fixture.ask_to_sort(BridgeSortDirection::Ascending);
    // The grid starts to wait for the new order's rows, and then takes a width
    // of the same columns.
    fixture.resize_to_first_draw(NARROW);
    fixture.resize_to_first_draw(NARROWER);
    fixture.answer_before_any_frame();
    fixture.settle();
    let top = fixture.top_of(ON_TOP);
    fixture.resize(WIDTH, SHORT);
    assert_eq!(fixture.top_of(ON_TOP), top);
    fixture.finish();
}

#[gpui::test]
async fn a_new_column_count_drawn_with_a_new_order_gives_no_place_back(_cx: &mut TestAppContext) {
    const LISTED_LAST: &str = "album-card-album-1-";
    let mut fixture = GridFixture::open(Albums::flat(61)).await;
    fixture.resize(NARROW, SHORT);
    // The first card stays on top, and the new order lists it last.
    fixture.scroll(40.);
    fixture.ask_to_sort(BridgeSortDirection::Ascending);
    // The grid starts to wait for the new order's rows, and then takes a width
    // of three columns, which it first draws with those rows.
    fixture.resize_to_first_draw(NARROW);
    fixture.resize_to_first_draw(WIDTH);
    fixture.answer_before_any_frame();
    fixture.settle();
    let top = fixture.top_of(LISTED_LAST);
    // A view shorter than a card has room to scroll past that card's top.
    fixture.resize(NARROW, SHORTER_THAN_A_CARD);
    assert_eq!(fixture.top_of(LISTED_LAST), top);
    fixture.finish();
}

/// As [`left_at_end`], with the first album, whose card is far above the view,
/// open.
async fn left_at_end_with_an_album_open() -> (GridFixture, Left) {
    let mut fixture = GridFixture::open(Albums::flat(61)).await;
    fixture.resize(WIDTH, SHORT);
    fixture.scroll(FAR);
    fixture.open_elsewhere("album-1");
    let left = Left { offset: fixture.scroll_place().0, last_top: fixture.top_of(LAST) };
    fixture.resize(NARROW, SHORT);
    (fixture, left)
}

#[gpui::test]
async fn closing_an_album_gives_no_place_back(_cx: &mut TestAppContext) {
    let (mut fixture, _) = left_at_end_with_an_album_open().await;
    fixture.close_elsewhere();
    let top = fixture.top_of(NARROW_TOP);
    fixture.resize(WIDTH, SHORT);
    assert_eq!(fixture.top_of(NARROW_TOP), top);
    fixture.finish();
}

#[gpui::test]
async fn the_open_album_leaving_keeps_the_way_back(_cx: &mut TestAppContext) {
    let (mut fixture, left) = left_at_end_with_an_album_open().await;
    let mut fewer = Albums::flat(61);
    fewer.flat.remove(0);
    fixture.change(fewer);
    assert_eq!(fixture.open_album(), None);
    fixture.resize(WIDTH, SHORT);
    assert_eq!(fixture.top_of(LAST), left.last_top);
    fixture.finish();
}

/// The id of the first card of the row that shows on top of the grid of 61 albums: the first row
/// that is not more than half scrolled past.
fn card_on_top(fixture: &mut GridFixture) -> &'static str {
    let cards = (1..=61).filter_map(|number| {
        let id: &'static str = format!("album-card-album-{number}-").leak();
        Some((id, fixture.bounds(id)?))
    });
    let shown = cards.filter(|(_, card)| card.origin.y >= -card.size.height / 2.);
    let first = shown.min_by_key(|(_, card)| (card.origin.y, card.origin.x));
    first.expect("the grid shows a card").0
}

#[gpui::test]
async fn an_album_leaving_with_its_detail_on_top_keeps_the_row_on_top(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(61)).await;
    fixture.click("album-card-album-1-");
    let detail = fixture.top_of("album-detail");
    fixture.scroll(f32::from(detail));
    assert_eq!(fixture.top_of("album-detail"), px(0.), "the detail is on top");
    let mut fewer = Albums::flat(61);
    fewer.flat.remove(0);
    fixture.change(fewer);
    assert_eq!(fixture.open_album(), None);
    let on_top = card_on_top(&mut fixture);
    let stood = fixture.top_of(on_top);
    // The grid keeps what shows on top through a new column count.
    fixture.within(columns_budget(), |fixture| fixture.resize(NARROW, HEIGHT));
    assert_eq!(fixture.top_of(on_top), stood);
    fixture.finish();
}
