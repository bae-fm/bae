use crate::{
    BridgeAlbumGridChange, BridgeAlbumGridDetailCard, BridgeAlbumGridDetailPlace,
    BridgeAlbumGridMetrics, BridgeAlbumGridPlaced, BridgeAlbumGridRowHeights, BridgeAlbumGridRows,
    BridgeAlbumGridWindowMark,
};

/// The place in thirteen albums of a card the grid knows `place` and `window`
/// of, with the drawn detail under it when `has_drawn_detail`.
fn place_of(
    place: BridgeAlbumGridPlaced,
    window: Option<BridgeAlbumGridWindowMark>,
    has_drawn_detail: bool,
    change: BridgeAlbumGridChange,
    list_failed: bool,
) -> BridgeAlbumGridDetailPlace {
    let heights =
        BridgeAlbumGridRowHeights { card_text: 60., card_text_without_artists: 44., heading: 50. };
    let rows =
        BridgeAlbumGridRows::flat(BridgeAlbumGridMetrics::new(1000., false), heights, 13, true);
    let card = BridgeAlbumGridDetailCard { place, window, has_drawn_detail };
    BridgeAlbumGridDetailPlace::of(card, change, &rows, list_failed)
}

#[test]
fn a_failed_place_read_leaves_the_card_unplaced() {
    let marked = Some(BridgeAlbumGridWindowMark::At(2));
    let place =
        place_of(BridgeAlbumGridPlaced::Unread, marked, true, BridgeAlbumGridChange::Same, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn the_windows_marked_row_wins_over_the_place() {
    let marked = Some(BridgeAlbumGridWindowMark::At(2));
    let place =
        place_of(BridgeAlbumGridPlaced::At(9), marked, true, BridgeAlbumGridChange::Albums, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::At(2));
}

#[test]
fn a_card_that_left_the_list_is_unplaced_before_the_window_answers_for_it() {
    let place =
        place_of(BridgeAlbumGridPlaced::Gone, None, true, BridgeAlbumGridChange::Order, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn the_card_under_the_drawn_detail_waits_for_the_window_to_answer_for_it() {
    let place =
        place_of(BridgeAlbumGridPlaced::At(2), None, true, BridgeAlbumGridChange::Same, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn a_card_in_another_order_waits_for_the_window_to_answer_for_it() {
    let place =
        place_of(BridgeAlbumGridPlaced::At(2), None, false, BridgeAlbumGridChange::Order, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn a_new_card_is_unplaced_until_the_window_answers_for_it() {
    let place =
        place_of(BridgeAlbumGridPlaced::At(2), None, false, BridgeAlbumGridChange::Same, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn an_unmarked_card_waits_for_its_place_in_another_order() {
    let outside = Some(BridgeAlbumGridWindowMark::Outside(0..8));
    let place = place_of(
        BridgeAlbumGridPlaced::Unanswered,
        outside,
        true,
        BridgeAlbumGridChange::Order,
        false,
    );
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn an_unmarked_card_without_a_place_is_unplaced_in_the_same_order() {
    let outside = Some(BridgeAlbumGridWindowMark::Outside(0..8));
    let place = place_of(
        BridgeAlbumGridPlaced::Unanswered,
        outside,
        true,
        BridgeAlbumGridChange::Same,
        false,
    );
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}

#[test]
fn an_unmarked_card_placed_in_the_window_waits() {
    let outside = Some(BridgeAlbumGridWindowMark::Outside(0..8));
    let place =
        place_of(BridgeAlbumGridPlaced::At(7), outside, true, BridgeAlbumGridChange::Same, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn an_unmarked_card_placed_outside_the_window_takes_its_place() {
    let outside = Some(BridgeAlbumGridWindowMark::Outside(0..8));
    let place =
        place_of(BridgeAlbumGridPlaced::At(8), outside, true, BridgeAlbumGridChange::Same, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::At(8));
}

#[test]
fn a_position_the_rows_lack_waits() {
    let marked = Some(BridgeAlbumGridWindowMark::At(13));
    let place =
        place_of(BridgeAlbumGridPlaced::At(13), marked, true, BridgeAlbumGridChange::Albums, false);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Wait);
}

#[test]
fn nothing_waits_on_a_list_whose_read_failed() {
    let outside = Some(BridgeAlbumGridWindowMark::Outside(0..8));
    let place =
        place_of(BridgeAlbumGridPlaced::At(7), outside, true, BridgeAlbumGridChange::Same, true);
    assert_eq!(place, BridgeAlbumGridDetailPlace::Unplaced);
}
