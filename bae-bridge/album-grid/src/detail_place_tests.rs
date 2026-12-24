use crate::{
    bridge_album_grid_detail_place, bridge_album_grid_window_moved, BridgeAlbumGridDetailCard,
    BridgeAlbumGridDetailPlace, BridgeAlbumGridPlaced, BridgeAlbumGridPositions,
    BridgeAlbumGridWindowMark,
};

/// The window over the first eight positions, with the card in `row` of it.
fn window(row: Option<u64>) -> Option<BridgeAlbumGridWindowMark> {
    Some(BridgeAlbumGridWindowMark { start: 0, row_count: 8, row })
}

/// The place in thirteen albums of a card the grid knows `place` and `window`
/// of, with the drawn detail under it when `has_drawn_detail`.
fn place_of(
    place: BridgeAlbumGridPlaced,
    window: Option<BridgeAlbumGridWindowMark>,
    has_drawn_detail: bool,
    another_order: bool,
    list_failed: bool,
) -> BridgeAlbumGridDetailPlace {
    let card = BridgeAlbumGridDetailCard { place, window, has_drawn_detail };
    BridgeAlbumGridDetailPlace::of(card, another_order, 13, list_failed)
}

/// The place by artist of the card in the window's row `row`, with the
/// positions `positions` says.
fn place_by_artist(row: u64, positions: BridgeAlbumGridPositions) -> BridgeAlbumGridDetailPlace {
    let card = BridgeAlbumGridDetailCard {
        place: BridgeAlbumGridPlaced::Unanswered,
        window: window(Some(row)),
        has_drawn_detail: false,
    };
    bridge_album_grid_detail_place(card, false, positions, false)
}

#[test]
fn a_failed_place_read_leaves_the_card_unplaced() {
    let marked = window(Some(2));
    let place = place_of(BridgeAlbumGridPlaced::Unread, marked, true, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn the_windows_marked_row_wins_over_the_place() {
    let marked = window(Some(2));
    let place = place_of(BridgeAlbumGridPlaced::At(9), marked, true, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::At(2));
}

#[test]
fn a_card_that_left_the_list_is_unplaced_before_the_window_answers_for_it() {
    let place = place_of(BridgeAlbumGridPlaced::Gone, None, true, true, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn the_card_under_the_drawn_detail_waits_for_the_window_to_answer_for_it() {
    let place = place_of(BridgeAlbumGridPlaced::At(2), None, true, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn a_card_in_another_order_waits_for_the_window_to_answer_for_it() {
    let place = place_of(BridgeAlbumGridPlaced::At(2), None, false, true, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn a_new_card_is_unplaced_until_the_window_answers_for_it() {
    let place = place_of(BridgeAlbumGridPlaced::At(2), None, false, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn an_unmarked_card_waits_for_its_place_in_another_order() {
    let outside = window(None);
    let place = place_of(BridgeAlbumGridPlaced::Unanswered, outside, true, true, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn an_unmarked_card_without_a_place_is_unplaced_in_the_same_order() {
    let outside = window(None);
    let place = place_of(BridgeAlbumGridPlaced::Unanswered, outside, true, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn an_unmarked_card_placed_in_the_window_waits() {
    let outside = window(None);
    let place = place_of(BridgeAlbumGridPlaced::At(7), outside, true, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn an_unmarked_card_placed_outside_the_window_takes_its_place() {
    let outside = window(None);
    let place = place_of(BridgeAlbumGridPlaced::At(8), outside, true, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::At(8));
}

#[test]
fn a_position_the_rows_lack_waits() {
    let marked = Some(BridgeAlbumGridWindowMark { start: 13, row_count: 8, row: Some(0) });
    let place = place_of(BridgeAlbumGridPlaced::At(13), marked, true, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn nothing_waits_on_a_list_whose_read_failed() {
    let outside = window(None);
    let place = place_of(BridgeAlbumGridPlaced::At(7), outside, true, false, true);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn a_marked_row_counts_from_the_windows_first_position() {
    let marked = Some(BridgeAlbumGridWindowMark { start: 4, row_count: 8, row: Some(3) });
    let place = place_of(BridgeAlbumGridPlaced::Unanswered, marked, false, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::At(7));
}

#[test]
fn an_unmarked_card_that_left_the_list_is_unplaced() {
    let place = place_of(BridgeAlbumGridPlaced::Gone, window(None), true, false, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn by_artist_the_positions_end_where_the_last_group_does() {
    let positions =
        BridgeAlbumGridPositions::ByArtist { last_first_position: 3, last_album_count: 1 };
    assert_eq!(place_by_artist(3, positions), BridgeAlbumGridDetailPlace::At(3));
    assert_eq!(place_by_artist(4, positions), BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn by_artist_a_card_waits_for_the_groups() {
    let positions = BridgeAlbumGridPositions::ByArtistBeforeGroups;
    assert_eq!(place_by_artist(0, positions), BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn a_window_says_when_its_card_has_left_a_position() {
    let mark = |row| BridgeAlbumGridWindowMark { start: 10, row_count: 5, row };
    assert!(!bridge_album_grid_window_moved(mark(Some(2)), 12));
    assert!(bridge_album_grid_window_moved(mark(Some(3)), 12));
    assert!(bridge_album_grid_window_moved(mark(None), 12));
    // The window says nothing of a position outside it.
    assert!(!bridge_album_grid_window_moved(mark(None), 20));
}
