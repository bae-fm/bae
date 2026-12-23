use bae_gpui_album_grid::{
    AlbumGridChange, AlbumGridDetailCard, AlbumGridDetailPlace, AlbumGridMetrics, AlbumGridPlaced,
    AlbumGridRowHeights, AlbumGridRows,
};
use bae_gpui_bae_kit::BridgeAlbumPlace;
use bae_gpui_bae_kit_services::WindowMark;

fn at(position: u64) -> AlbumGridPlaced {
    AlbumGridPlaced::At(BridgeAlbumPlace { position, section_id: None })
}

/// The place in thirteen albums of a card the grid knows `place` and `window`
/// of, with the drawn detail under it when `has_drawn_detail`.
fn place_of(
    place: AlbumGridPlaced,
    window: Option<WindowMark>,
    has_drawn_detail: bool,
    change: AlbumGridChange,
    list_failed: bool,
) -> AlbumGridDetailPlace {
    let heights =
        AlbumGridRowHeights { card_text: 60., card_text_without_artists: 44., heading: 50. };
    let rows = AlbumGridRows::flat(AlbumGridMetrics::new(1000., false), heights, 13, true);
    let card = AlbumGridDetailCard { place, window, has_drawn_detail };
    AlbumGridDetailPlace::of(card, change, &rows, list_failed)
}

#[test]
fn a_failed_place_read_leaves_the_card_unplaced() {
    let marked = Some(WindowMark::At(2));
    let place = place_of(AlbumGridPlaced::Unread, marked, true, AlbumGridChange::Same, false);
    assert_eq!(place, AlbumGridDetailPlace::Unplaced);
}

#[test]
fn the_windows_marked_row_wins_over_the_place() {
    let marked = Some(WindowMark::At(2));
    let place = place_of(at(9), marked, true, AlbumGridChange::Albums, false);
    assert_eq!(place, AlbumGridDetailPlace::At(2));
}

#[test]
fn a_card_that_left_the_list_is_unplaced_before_the_window_answers_for_it() {
    let place = place_of(AlbumGridPlaced::Gone, None, true, AlbumGridChange::Order, false);
    assert_eq!(place, AlbumGridDetailPlace::Unplaced);
}

#[test]
fn the_card_under_the_drawn_detail_waits_for_the_window_to_answer_for_it() {
    let place = place_of(at(2), None, true, AlbumGridChange::Same, false);
    assert_eq!(place, AlbumGridDetailPlace::Wait);
}

#[test]
fn a_card_in_another_order_waits_for_the_window_to_answer_for_it() {
    let place = place_of(at(2), None, false, AlbumGridChange::Order, false);
    assert_eq!(place, AlbumGridDetailPlace::Wait);
}

#[test]
fn a_new_card_is_unplaced_until_the_window_answers_for_it() {
    let place = place_of(at(2), None, false, AlbumGridChange::Same, false);
    assert_eq!(place, AlbumGridDetailPlace::Unplaced);
}

#[test]
fn an_unmarked_card_waits_for_its_place_in_another_order() {
    let outside = Some(WindowMark::Outside(0..8));
    let place = place_of(AlbumGridPlaced::Unanswered, outside, true, AlbumGridChange::Order, false);
    assert_eq!(place, AlbumGridDetailPlace::Wait);
}

#[test]
fn an_unmarked_card_without_a_place_is_unplaced_in_the_same_order() {
    let outside = Some(WindowMark::Outside(0..8));
    let place = place_of(AlbumGridPlaced::Unanswered, outside, true, AlbumGridChange::Same, false);
    assert_eq!(place, AlbumGridDetailPlace::Unplaced);
}

#[test]
fn an_unmarked_card_placed_in_the_window_waits() {
    let outside = Some(WindowMark::Outside(0..8));
    let place = place_of(at(7), outside, true, AlbumGridChange::Same, false);
    assert_eq!(place, AlbumGridDetailPlace::Wait);
}

#[test]
fn an_unmarked_card_placed_outside_the_window_takes_its_place() {
    let outside = Some(WindowMark::Outside(0..8));
    let place = place_of(at(8), outside, true, AlbumGridChange::Same, false);
    assert_eq!(place, AlbumGridDetailPlace::At(8));
}

#[test]
fn a_position_the_rows_lack_waits() {
    let marked = Some(WindowMark::At(13));
    let place = place_of(at(13), marked, true, AlbumGridChange::Albums, false);
    assert_eq!(place, AlbumGridDetailPlace::Wait);
}

#[test]
fn nothing_waits_on_a_list_whose_read_failed() {
    let outside = Some(WindowMark::Outside(0..8));
    let place = place_of(at(7), outside, true, AlbumGridChange::Same, true);
    assert_eq!(place, AlbumGridDetailPlace::Unplaced);
}
