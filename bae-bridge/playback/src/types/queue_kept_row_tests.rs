use super::*;

fn lane(count: u32, taken: &[u32]) -> BridgeQueueLaneAtDrop {
    BridgeQueueLaneAtDrop { count, taken: taken.to_vec() }
}

#[test]
fn a_drop_keeps_the_first_row_down_that_it_did_not_take() {
    assert_eq!(bridge_queue_row_to_keep(lane(10, &[3, 4]), 3), Some(5));
}

#[test]
fn a_drop_at_the_lanes_end_keeps_the_row_above() {
    assert_eq!(bridge_queue_row_to_keep(lane(5, &[3, 4]), 3), Some(2));
}

#[test]
fn a_drop_that_took_each_place_keeps_none() {
    assert_eq!(bridge_queue_row_to_keep(lane(2, &[0, 1]), 1), None);
}

#[test]
fn the_row_after_a_removed_kept_row_stands_for_it() {
    assert_eq!(lane(10, &[5, 6]).standing_for(5), Some(7));
}

#[test]
fn a_removed_kept_row_with_no_row_after_it_has_none_stand_for_it() {
    assert_eq!(lane(10, &[9]).standing_for(9), None);
}

#[test]
fn a_removed_kept_row_is_still_reported_at_its_place() {
    let top = bridge_queue_top_row(lane(20, &[5]), Some(5), 4, 12, true);
    assert_eq!(top, Some(BridgeQueueTopRow::KeptOnScreen { place: 5, row: 6 }));
}

#[test]
fn a_kept_row_scrolled_away_is_reported_off_screen() {
    let top = bridge_queue_top_row(lane(40, &[]), Some(1), 20, 30, true);
    assert_eq!(top, Some(BridgeQueueTopRow::KeptOffScreen { place: 1 }));
}

#[test]
fn a_heading_on_top_reports_the_first_row_and_keeps_none() {
    let top = bridge_queue_top_row(lane(10, &[]), None, 0, 5, false);
    assert_eq!(top, Some(BridgeQueueTopRow::Other { place: 0, table_keeps: false }));
}

#[test]
fn a_dragged_row_on_top_keeps_the_row_under_it() {
    let top = bridge_queue_top_row(lane(10, &[2]), None, 2, 8, true);
    assert_eq!(top, Some(BridgeQueueTopRow::Other { place: 3, table_keeps: true }));
}

#[test]
fn a_drop_that_took_each_row_on_screen_reports_the_first_and_keeps_none() {
    let top = bridge_queue_top_row(lane(10, &[2, 3]), None, 2, 4, true);
    assert_eq!(top, Some(BridgeQueueTopRow::Other { place: 2, table_keeps: false }));
}

#[test]
fn no_row_of_the_lane_on_screen_reports_none() {
    assert_eq!(bridge_queue_top_row(lane(10, &[]), None, 0, 0, false), None);
}

#[test]
fn a_return_with_no_kept_row_keeps_the_first_row_that_was_not_taken() {
    let row = bridge_queue_row_kept_at_return(lane(10, &[3]), None, Some(3));
    assert_eq!(row, Some(BridgeQueueReturnRow { row: 4, place: 4 }));
}

#[test]
fn a_return_keeps_the_row_that_stands_for_the_removed_kept_one() {
    let row = bridge_queue_row_kept_at_return(lane(10, &[5]), Some(5), Some(2));
    assert_eq!(row, Some(BridgeQueueReturnRow { row: 6, place: 5 }));
}

#[test]
fn a_return_under_a_heading_keeps_none() {
    assert_eq!(bridge_queue_row_kept_at_return(lane(10, &[]), Some(2), None), None);
}
