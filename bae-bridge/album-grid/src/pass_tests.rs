use crate::{
    bridge_album_grid_section_of,
    layout_tests::{HEIGHTS, PITCH},
    BridgeAlbumGridAnchor, BridgeAlbumGridArea, BridgeAlbumGridCarry, BridgeAlbumGridCell,
    BridgeAlbumGridChange, BridgeAlbumGridGroupPositions, BridgeAlbumGridKeptCard,
    BridgeAlbumGridList, BridgeAlbumGridListed, BridgeAlbumGridListedGroup,
    BridgeAlbumGridMeasures, BridgeAlbumGridMetrics, BridgeAlbumGridOpenDetail,
    BridgeAlbumGridPass, BridgeAlbumGridPinned, BridgeAlbumGridPlaced, BridgeAlbumGridReach,
    BridgeAlbumGridRect, BridgeAlbumGridSlot, BridgeAlbumGridSpan, BridgeAlbumGridState,
    BridgeAlbumGridWindowGroup, BridgeAlbumGridWindowMark,
};

/// An area that shows 700 points of the rows, under no heading.
const AREA: BridgeAlbumGridArea = BridgeAlbumGridArea {
    height: 700.,
    open_heading: 0.,
    collapsed_heading: 0.,
    collapse_track: 64.,
    scale: None,
};

/// Under a heading 100 points tall, which collapses to 50.
const HEADING_AREA: BridgeAlbumGridArea = BridgeAlbumGridArea {
    height: 750.,
    open_heading: 100.,
    collapsed_heading: 50.,
    collapse_track: 64.,
    scale: Some(2.),
};

const REACH: BridgeAlbumGridReach = BridgeAlbumGridReach { step: 0.5, above: 0.75, below: 2.25 };

fn measures(detail: Option<(u64, f64)>, area: BridgeAlbumGridArea) -> BridgeAlbumGridMeasures {
    BridgeAlbumGridMeasures {
        metrics: BridgeAlbumGridMetrics::new(1000., false),
        heights: HEIGHTS,
        detail: detail.map(|(position, height)| BridgeAlbumGridOpenDetail { position, height }),
        area,
        reach: REACH,
    }
}

fn group(first_position: u64, artist_lines: Vec<bool>) -> BridgeAlbumGridListedGroup {
    let album_count = artist_lines.len() as u64;
    let section_id = format!("artist-{first_position}");
    let positions = BridgeAlbumGridGroupPositions { first_position, album_count };
    BridgeAlbumGridListedGroup { section_id, positions, artist_lines }
}

fn at_rest(offset: f64) -> BridgeAlbumGridState {
    BridgeAlbumGridState { anchor: None, offset }
}

fn flat(positions: u64) -> std::sync::Arc<BridgeAlbumGridList> {
    let listed = BridgeAlbumGridListed::Flat { positions, shows_artist_line: true };
    BridgeAlbumGridList::new(listed, BridgeAlbumGridMetrics::new(1000., false))
}

/// Twenty rows of four cards.
fn twenty_rows(
    detail: Option<(u64, f64)>,
    area: BridgeAlbumGridArea,
    state: BridgeAlbumGridState,
) -> BridgeAlbumGridPass {
    flat(80).pass(measures(detail, area), state, None)
}

fn card(position: u64) -> BridgeAlbumGridCell {
    BridgeAlbumGridCell::Card { position }
}

#[test]
fn a_pass_stands_at_the_anchor_and_at_the_offset() {
    let anchor = BridgeAlbumGridAnchor { slot: BridgeAlbumGridSlot::Card(12), delta: 10. };
    let state = BridgeAlbumGridState { anchor: Some(anchor), offset: 0. };
    let pass = twenty_rows(None, AREA, state);
    assert_eq!(pass.anchored.offset, 3. * PITCH + 10.);
    assert_eq!(pass.resting.offset, 0.);
}

#[test]
fn the_heading_collapses_with_the_first_points_of_scroll() {
    let stand = |offset| twenty_rows(None, HEADING_AREA, at_rest(offset)).resting;
    assert_eq!(stand(-5.).offset, 0.);
    assert_eq!(stand(-5.).heading_height, 100.);
    assert!((stand(16.).collapse - 0.25).abs() < 1e-6);
    assert_eq!(stand(16.).heading_height, 87.5);
    let end = stand(100_000.);
    assert_eq!(end.collapse, 1.);
    // Twenty rows and the space under them, less the 700 points the rows show
    // in under the collapsed heading.
    assert_eq!(end.offset, 20. * PITCH - 32. + 16. - 700.);
}

#[test]
fn the_end_of_short_content_stops_the_heading_part_way() {
    // Content 30 points taller than the rows show in under the open heading.
    let area = BridgeAlbumGridArea { scale: None, ..HEADING_AREA };
    let content = 680.;
    let stand = area.settle(1_000., content);
    let collapse = 30. / (64. + 50.);
    assert!((stand.collapse - collapse).abs() < 1e-6);
    assert!((stand.offset - 64. * collapse).abs() < 1e-4);
}

#[test]
fn the_end_stops_a_card_short_until_its_detail_opens() {
    let top = 19. * PITCH;
    let closed = twenty_rows(None, AREA, at_rest(0.));
    assert!(closed.laid.settle(top).offset < top);
    let open = twenty_rows(Some((76, 1000.)), AREA, at_rest(0.));
    assert_eq!(open.laid.settle(top).offset, top);
}

/// Checks that the rows built at `offset` reach three quarters of the view
/// above it and one view and three quarters below it. The span moves in steps
/// of half the view, 350 points.
fn assert_the_built_span_covers(offset: f64) {
    let pass = twenty_rows(None, AREA, at_rest(offset));
    assert!(pass.built.top <= offset - 700. * 0.75 + 0.01);
    assert!(pass.built.bottom >= offset + 700. * 1.75 - 0.01);
}

#[test]
fn the_built_span_covers_the_view_on_a_step() {
    assert_the_built_span_covers(700.);
}

#[test]
fn the_built_span_covers_the_view_just_past_a_step() {
    assert_the_built_span_covers(701.);
}

#[test]
fn the_built_span_covers_the_view_just_short_of_the_next_step() {
    assert_the_built_span_covers(1049.);
}

#[test]
fn a_grid_at_its_top_builds_from_the_step_above_it() {
    let pass = twenty_rows(None, AREA, at_rest(0.));
    assert_eq!(pass.built, BridgeAlbumGridSpan { top: -875., bottom: 1225. });
}

#[test]
fn the_cells_of_a_pass_stand_in_their_columns_and_across_their_rows() {
    let pass = flat(6).pass(measures(Some((1, 300.)), AREA), at_rest(0.), None);
    let cells: Vec<_> = pass.cells.iter().map(|placed| placed.cell).collect();
    let detail = BridgeAlbumGridCell::Detail { position: 1 };
    assert_eq!(cells, [card(0), card(1), card(2), card(3), detail, card(4), card(5)]);
    let height = PITCH - 32.;
    assert_eq!(
        pass.cells[1].frame,
        BridgeAlbumGridRect { left: 16. + 218. + 32., top: 0., width: 218., height }
    );
    assert_eq!(
        pass.cells[4].frame,
        BridgeAlbumGridRect { left: 16., top: height + 16., width: 968., height: 300. }
    );
}

#[test]
fn a_frame_answers_for_the_places_the_rows_have() {
    let pass = twenty_rows(Some((5, 300.)), AREA, at_rest(0.));
    let detail = BridgeAlbumGridCell::Detail { position: 5 };
    let other = BridgeAlbumGridCell::Detail { position: 6 };
    let heading = BridgeAlbumGridCell::Heading { section: 0 };
    let top = |cell| pass.laid.frame(cell).map(|frame| frame.top);
    assert_eq!(top(card(9)), Some(2. * PITCH + 16. + 300.));
    assert_eq!(top(detail), Some(PITCH + PITCH - 32. + 16.));
    assert_eq!(pass.laid.frame(card(80)), None);
    assert_eq!(pass.laid.frame(other), None);
    assert_eq!(pass.laid.frame(heading), None);
}

#[test]
fn the_pinned_heading_is_the_last_above_the_offset() {
    let metrics = BridgeAlbumGridMetrics::new(1000., false);
    let groups = vec![group(0, vec![true; 2]), group(2, vec![true; 3])];
    let list = BridgeAlbumGridList::new(BridgeAlbumGridListed::Grouped { groups }, metrics);
    let pass = list.pass(measures(None, AREA), at_rest(0.), None);
    let second = 50. + 32. + PITCH;
    assert_eq!(pass.laid.pinned(0.), None);
    assert_eq!(
        pass.laid.pinned(1.),
        Some(BridgeAlbumGridPinned { section: 0, next_top: Some(second) })
    );
    assert_eq!(
        pass.laid.pinned(second + 1.),
        Some(BridgeAlbumGridPinned { section: 1, next_top: None })
    );
}

#[test]
fn the_list_answers_the_section_a_card_stands_in() {
    let metrics = BridgeAlbumGridMetrics::new(1000., false);
    let groups = vec![group(0, vec![true; 2]), group(2, vec![true; 1])];
    let list = BridgeAlbumGridList::new(BridgeAlbumGridListed::Grouped { groups }, metrics);
    assert_eq!(list.section_of(1), Some(0));
    assert_eq!(list.section_of(2), Some(1));
    assert_eq!(list.section_of(3), None);
}

#[test]
fn a_position_is_in_the_section_whose_group_has_it() {
    let groups = || {
        vec![
            BridgeAlbumGridGroupPositions { first_position: 0, album_count: 2 },
            BridgeAlbumGridGroupPositions { first_position: 2, album_count: 3 },
        ]
    };
    assert_eq!(bridge_album_grid_section_of(1, groups()), Some(0));
    assert_eq!(bridge_album_grid_section_of(2, groups()), Some(1));
    assert_eq!(bridge_album_grid_section_of(5, groups()), None);
}

#[test]
fn a_scroll_names_the_slot_on_top_and_the_rows_to_build() {
    let pass = twenty_rows(None, HEADING_AREA, at_rest(0.));
    let scrolled = pass.laid.scrolled(3. * PITCH + 10.);
    let anchor = BridgeAlbumGridAnchor { slot: BridgeAlbumGridSlot::Card(12), delta: 10. };
    assert_eq!(scrolled.anchor, Some(anchor));
    assert_eq!(scrolled.collapse, 1.);
    assert_ne!(scrolled.built, pass.built);
}

#[test]
fn cards_share_a_row_by_the_columns() {
    let list = flat(6);
    assert!(list.shares_row(0, 3));
    assert!(!list.shares_row(3, 4));
    assert!(!list.shares_row(6, 7));
}

#[test]
fn rows_of_one_list_are_the_same_until_a_measure_differs() {
    let pass = twenty_rows(None, AREA, at_rest(0.));
    assert!(pass.laid.same_rows(twenty_rows(None, HEADING_AREA, at_rest(9.)).laid));
    assert!(!pass.laid.same_rows(twenty_rows(Some((5, 300.)), AREA, at_rest(0.)).laid));
}

/// What a change to another order does with the first card, which stands on
/// top of the rows drawn at `offset` under `HEADING_AREA`'s heading, when the
/// order has it at `position`.
fn carried(position: u64, offset: f64) -> BridgeAlbumGridCarry {
    let kept = BridgeAlbumGridKeptCard {
        anchor: BridgeAlbumGridAnchor { slot: BridgeAlbumGridSlot::Card(0), delta: offset },
        placed: BridgeAlbumGridPlaced::At(position),
        window: Some(BridgeAlbumGridWindowMark { start: 0, row_count: 80, row: Some(position) }),
        offset,
    };
    flat(80).carry(kept, BridgeAlbumGridChange::Order, measures(None, HEADING_AREA))
}

/// How high on screen the card at `position` stands, and how far the heading
/// is collapsed, once that change has carried the anchor to it.
fn carried_on_screen(position: u64, offset: f64) -> (f64, f64) {
    let carried = carried(position, offset);
    let BridgeAlbumGridCarry::Move(anchor) = carried else {
        panic!("the carried card moves the anchor, and it gave {carried:?}");
    };
    let state = BridgeAlbumGridState { anchor: Some(anchor), offset };
    let stand = twenty_rows(None, HEADING_AREA, state).anchored;
    let row_top = (position / 4) as f64 * PITCH;
    (stand.heading_height + row_top - stand.offset, stand.collapse)
}

#[test]
fn a_carried_card_keeps_its_height_under_the_heading() {
    // 16 points down, the heading is 87.5 tall and the first card stands
    // 71.5 down the screen. Its new row is far down, so the heading collapses.
    assert_eq!(carried_on_screen(40, 16.), (71.5, 1.));
    // Its new row is the first, so the grid stays where it is.
    let (on_screen, collapse) = carried_on_screen(0, 16.);
    assert!((on_screen - 71.5).abs() < 1e-6);
    assert!((collapse - 0.25).abs() < 1e-6);
}

#[test]
fn an_anchor_that_stays_on_its_slot_keeps_its_delta() {
    // The app set the anchor to scroll far down from the offset it has drawn, under which the
    // heading stands taller.
    let anchor = BridgeAlbumGridAnchor { slot: BridgeAlbumGridSlot::Card(0), delta: 200. };
    let kept = BridgeAlbumGridKeptCard {
        anchor,
        placed: BridgeAlbumGridPlaced::At(0),
        window: Some(BridgeAlbumGridWindowMark { start: 0, row_count: 80, row: Some(0) }),
        offset: 16.,
    };
    let carried = flat(80).carry(kept, BridgeAlbumGridChange::Same, measures(None, HEADING_AREA));
    assert_eq!(carried, BridgeAlbumGridCarry::Move(anchor));
}

#[test]
fn a_grid_at_its_top_keeps_no_card_through_a_change() {
    assert_eq!(carried(40, 0.), BridgeAlbumGridCarry::Release);
}

/// Three artists' groups, of the positions 0 to 2, 3 and 4, and 5 to 8.
fn three_groups() -> std::sync::Arc<BridgeAlbumGridList> {
    let groups = vec![group(0, vec![true; 3]), group(3, vec![true; 2]), group(5, vec![true; 4])];
    let listed = BridgeAlbumGridListed::Grouped { groups };
    BridgeAlbumGridList::new(listed, BridgeAlbumGridMetrics::new(1000., false))
}

/// A window's group of the artist whose group starts at `artist` in
/// [`three_groups`], said to start at `first_position`.
fn window_group(artist: u64, first_position: u64) -> BridgeAlbumGridWindowGroup {
    BridgeAlbumGridWindowGroup { section_id: format!("artist-{artist}"), first_position }
}

#[test]
fn a_windows_row_is_in_the_last_group_that_starts_by_it() {
    let groups = [window_group(3, 3), window_group(5, 5)];
    let artist = |position| {
        let group = BridgeAlbumGridWindowGroup::of(&groups, position)?;
        Some(group.section_id.as_str())
    };
    assert_eq!(artist(4), Some("artist-3"));
    assert_eq!(artist(5), Some("artist-5"));
    assert_eq!(artist(7), Some("artist-5"));
    assert_eq!(BridgeAlbumGridWindowGroup::of(&[], 0), None);
}

#[test]
fn a_window_agrees_with_the_groups_its_rows_are_in() {
    let list = three_groups();
    assert!(list.agrees_with_window(vec![window_group(0, 0), window_group(3, 3)], 4));
    assert!(list.agrees_with_window(vec![window_group(3, 3), window_group(5, 5)], 9));
    // A window inside one group.
    assert!(list.agrees_with_window(vec![window_group(5, 5)], 8));
}

#[test]
fn a_window_disagrees_with_a_group_that_starts_elsewhere_or_has_another_artist() {
    let list = three_groups();
    assert!(!list.agrees_with_window(vec![window_group(3, 2)], 4));
    assert!(!list.agrees_with_window(vec![window_group(3, 4)], 5));
    assert!(!list.agrees_with_window(vec![window_group(0, 3)], 4));
    assert!(!list.agrees_with_window(vec![window_group(0, 0), window_group(5, 3)], 5));
}

#[test]
fn a_window_disagrees_with_groups_that_have_one_between_two_of_its_own() {
    let list = three_groups();
    assert!(!list.agrees_with_window(vec![window_group(0, 0), window_group(5, 5)], 6));
}

#[test]
fn a_window_disagrees_with_a_last_group_that_ends_before_it_does() {
    let list = three_groups();
    assert!(!list.agrees_with_window(vec![window_group(0, 0)], 4));
    assert!(!list.agrees_with_window(vec![window_group(5, 5)], 10));
}

#[test]
fn a_window_with_no_rows_agrees_with_groups_that_end_where_it_stands() {
    let list = three_groups();
    assert!(list.agrees_with_window(Vec::new(), 9));
    assert!(!list.agrees_with_window(Vec::new(), 8));
    assert!(!list.agrees_with_window(Vec::new(), 10));
    let listed = BridgeAlbumGridListed::Grouped { groups: Vec::new() };
    let empty = BridgeAlbumGridList::new(listed, BridgeAlbumGridMetrics::new(1000., false));
    assert!(empty.agrees_with_window(Vec::new(), 0));
}

#[test]
fn a_flat_list_agrees_with_each_window() {
    let list = flat(80);
    assert!(list.agrees_with_window(Vec::new(), 0));
    assert!(list.agrees_with_window(vec![window_group(3, 7)], 90));
}
