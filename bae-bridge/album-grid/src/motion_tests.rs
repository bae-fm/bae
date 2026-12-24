use std::sync::Arc;

use crate::{
    layout_tests::HEIGHTS, BridgeAlbumGridArea, BridgeAlbumGridBefore, BridgeAlbumGridCell,
    BridgeAlbumGridChange, BridgeAlbumGridLeaving, BridgeAlbumGridList, BridgeAlbumGridListed,
    BridgeAlbumGridMeasures, BridgeAlbumGridMetrics, BridgeAlbumGridOpenDetail,
    BridgeAlbumGridPass, BridgeAlbumGridPose, BridgeAlbumGridReach, BridgeAlbumGridRect,
    BridgeAlbumGridSpan, BridgeAlbumGridSpring, BridgeAlbumGridState,
};

/// Four columns of cards.
const WIDE: f64 = 1000.;
/// One column, whose rows take most cards out of the built span.
const NARROW: f64 = 300.;

/// Eighty cards at `width`, in a view 700 points tall, at `offset`.
fn pass(
    width: f64,
    detail: Option<u64>,
    offset: f64,
    before: Option<BridgeAlbumGridBefore>,
) -> BridgeAlbumGridPass {
    pass_of(80, width, detail, offset, before)
}

/// [`pass`] of `positions` cards.
fn pass_of(
    positions: u64,
    width: f64,
    detail: Option<u64>,
    offset: f64,
    before: Option<BridgeAlbumGridBefore>,
) -> BridgeAlbumGridPass {
    let metrics = BridgeAlbumGridMetrics::new(width, false);
    let listed = BridgeAlbumGridListed::Flat { positions, shows_artist_line: true };
    BridgeAlbumGridList::new(listed, metrics).pass(
        BridgeAlbumGridMeasures {
            metrics,
            heights: HEIGHTS,
            detail: detail.map(|position| BridgeAlbumGridOpenDetail { position, height: 300. }),
            area: BridgeAlbumGridArea {
                height: 700.,
                open_heading: 0.,
                collapsed_heading: 0.,
                collapse_track: 64.,
                scale: None,
            },
            reach: BridgeAlbumGridReach { step: 0.5, above: 0.75, below: 2.25 },
        },
        BridgeAlbumGridState { anchor: None, offset },
        before,
    )
}

/// What the app drew as `drawn` at `offset`, before a change of the grid's own.
fn before(drawn: &BridgeAlbumGridPass, offset: f64) -> BridgeAlbumGridBefore {
    BridgeAlbumGridBefore {
        laid: Arc::clone(&drawn.laid),
        offset,
        shown: BridgeAlbumGridSpan { top: offset, bottom: offset + 700. },
        change: BridgeAlbumGridChange::Same,
        side_pane_moved: false,
        detail_switched: false,
        detail_stood: None,
    }
}

fn card(position: u64) -> BridgeAlbumGridCell {
    BridgeAlbumGridCell::Card { position }
}

fn shown(frame: BridgeAlbumGridRect) -> BridgeAlbumGridPose {
    BridgeAlbumGridPose { frame, opacity: 1. }
}

/// Where `pass` starts `cell`.
fn start(pass: &BridgeAlbumGridPass, cell: BridgeAlbumGridCell) -> Option<BridgeAlbumGridPose> {
    pass.cells.iter().find(|placed| placed.cell == cell).expect("a built cell").from
}

fn leaving(
    pass: &BridgeAlbumGridPass,
    cell: BridgeAlbumGridCell,
) -> Option<BridgeAlbumGridLeaving> {
    let motion = pass.motion.as_ref().expect("a motion");
    motion.leaving.iter().find(|leaving| leaving.cell == cell).copied()
}

#[test]
fn a_column_change_starts_each_cell_where_the_drawn_rows_put_it() {
    let drawn = pass(WIDE, None, 0., None);
    let after = pass(NARROW, None, 0., Some(before(&drawn, 0.)));
    let spring = after.motion.as_ref().map(|motion| motion.spring);
    assert_eq!(spring, Some(BridgeAlbumGridSpring::Grid));
    assert_eq!(start(&after, card(1)), drawn.laid.frame(card(1)).map(shown));
}

#[test]
fn a_change_with_no_spring_has_no_motion() {
    let drawn = pass(WIDE, None, 0., None);
    let resorted =
        BridgeAlbumGridBefore { change: BridgeAlbumGridChange::Order, ..before(&drawn, 0.) };
    let after = pass(NARROW, None, 0., Some(resorted));
    assert_eq!(after.motion, None);
    assert_eq!(start(&after, card(1)), None);
}

#[test]
fn a_card_taken_out_of_the_built_span_leaves_for_its_new_place() {
    let drawn = pass(WIDE, None, 0., None);
    let after = pass(NARROW, None, 0., Some(before(&drawn, 0.)));
    let left = leaving(&after, card(7)).expect("card 7 leaves");
    assert_eq!(Some(left.from), drawn.laid.frame(card(7)).map(shown));
    assert_eq!(Some(left.to), after.laid.frame(card(7)).map(shown));
    assert_eq!(leaving(&after, card(0)), None);
}

#[test]
fn a_card_leaves_at_once_when_albums_come_or_go() {
    let drawn = pass(WIDE, None, 0., None);
    let grown =
        BridgeAlbumGridBefore { change: BridgeAlbumGridChange::Albums, ..before(&drawn, 0.) };
    let after = pass(NARROW, None, 0., Some(grown));
    assert_eq!(leaving(&after, card(7)), None);
}

/// Where the detail of the card at position 1 starts as it opens, having stood
/// at `stood`, and where it ends.
fn opened(stood: Option<BridgeAlbumGridRect>) -> (BridgeAlbumGridPose, BridgeAlbumGridRect) {
    let drawn = pass(WIDE, None, 0., None);
    let switched =
        BridgeAlbumGridBefore { detail_switched: true, detail_stood: stood, ..before(&drawn, 0.) };
    let after = pass(WIDE, Some(1), 0., Some(switched));
    let cell = BridgeAlbumGridCell::Detail { position: 1 };
    let from = start(&after, cell).expect("a detail's start");
    (from, after.laid.frame(cell).expect("the detail"))
}

#[test]
fn a_new_detail_opens_from_nothing_at_its_top_and_fades_in() {
    let (from, end) = opened(None);
    let closed = BridgeAlbumGridRect { height: 0., ..end };
    assert_eq!(from, BridgeAlbumGridPose { frame: closed, opacity: 0. });
}

#[test]
fn a_detail_still_closing_opens_again_at_full_opacity() {
    let stood = BridgeAlbumGridRect { left: 16., top: 40., width: 968., height: 0. };
    let (from, end) = opened(Some(stood));
    assert_eq!(from, shown(BridgeAlbumGridRect { height: 0., ..end }));
}

#[test]
fn a_standing_detail_starts_where_it_stood() {
    let stood = BridgeAlbumGridRect { left: 16., top: 40., width: 968., height: 120. };
    assert_eq!(opened(Some(stood)).0, shown(stood));
}

/// The detail of the card at position 5 closes, under the row whose last card
/// is at position 7, as the grid narrows to one column and scrolls 100 points
/// back: how it leaves, and how far that card's row moves.
fn closed(change: BridgeAlbumGridChange) -> (BridgeAlbumGridLeaving, f64) {
    let drawn = pass(WIDE, Some(5), 100., None);
    let switched = BridgeAlbumGridBefore { detail_switched: true, change, ..before(&drawn, 100.) };
    let after = pass(NARROW, None, 0., Some(switched));
    let cell = BridgeAlbumGridCell::Detail { position: 5 };
    let was = drawn.laid.frame(card(5)).expect("the drawn card").top;
    let now = after.laid.frame(card(5)).expect("the card").top;
    let stood = drawn.laid.frame(cell).expect("the drawn detail");
    let left = leaving(&after, cell).expect("the detail closes");
    assert_eq!(left.from, shown(BridgeAlbumGridRect { top: stood.top - 100., ..stood }));
    assert_eq!(left.to.opacity, 0.);
    (left, now - was)
}

#[test]
fn a_closing_detail_closes_under_its_rows_new_place() {
    let (left, row_moved) = closed(BridgeAlbumGridChange::Same);
    assert_ne!(row_moved, 0.);
    // The row moves from where the screen showed it, which the scroll moved.
    let top = left.from.frame.top + 100. + row_moved;
    assert_eq!(left.to.frame, BridgeAlbumGridRect { top, height: 0., ..left.from.frame });
}

#[test]
fn a_closing_detail_closes_where_it_stood_as_albums_come_or_go() {
    let (left, _) = closed(BridgeAlbumGridChange::Albums);
    assert_eq!(left.to.frame, BridgeAlbumGridRect { height: 0., ..left.from.frame });
}

#[test]
fn an_open_detail_that_stays_leaves_the_view_for_its_new_place() {
    // Under a card far down the narrow grid's rows, out of its built span.
    let drawn = pass(WIDE, Some(5), 0., None);
    let after = pass(NARROW, Some(5), 0., Some(before(&drawn, 0.)));
    let cell = BridgeAlbumGridCell::Detail { position: 5 };
    let left = leaving(&after, cell).expect("the detail leaves");
    assert_eq!(Some(left.to), after.laid.frame(cell).map(shown));
}

#[test]
fn an_open_detail_stays_in_the_motion_as_an_album_comes_before_it() {
    let drawn = pass(WIDE, Some(5), 0., None);
    let grown =
        BridgeAlbumGridBefore { change: BridgeAlbumGridChange::Albums, ..before(&drawn, 0.) };
    let after = pass(NARROW, Some(6), 0., Some(grown));
    let left = leaving(&after, BridgeAlbumGridCell::Detail { position: 5 }).expect("it leaves");
    let now = after.laid.frame(BridgeAlbumGridCell::Detail { position: 6 });
    assert_eq!(Some(left.to), now.map(shown));
}

#[test]
fn rows_of_an_unchanged_list_that_lose_a_drawn_card_say_so() {
    let drawn = pass(WIDE, None, 0., None);
    let after = pass_of(6, NARROW, None, 0., Some(before(&drawn, 0.)));
    let motion = after.motion.as_ref().expect("a motion");
    assert_eq!(motion.lost.first(), Some(&card(6)));
    assert!(leaving(&after, card(6)).is_none());
}

#[test]
fn albums_that_go_lose_no_card() {
    let drawn = pass(WIDE, None, 0., None);
    let gone =
        BridgeAlbumGridBefore { change: BridgeAlbumGridChange::Albums, ..before(&drawn, 0.) };
    let after = pass_of(6, NARROW, None, 0., Some(gone));
    assert_eq!(after.motion.expect("a motion").lost, []);
}
