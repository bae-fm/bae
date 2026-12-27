use super::*;

const HEADING: f64 = 30.;
const ROW: f64 = 50.;
const PLAY: i64 = 1;

fn heading(lane: BridgeQueueLane) -> BridgeQueuePart {
    BridgeQueuePart::Heading { lane, height: HEADING }
}

/// The entries of `read`, each a place and an id.
fn read_of(read: &[(u32, &str)]) -> Vec<BridgeQueueReadEntry> {
    read.iter()
        .map(|&(place, id)| BridgeQueueReadEntry { place, entry_id: id.to_owned() })
        .collect()
}

/// Up next with `count` entries, of which the app read those of `read`.
fn up_next_of(count: u32, read: &[(u32, &str)]) -> BridgeQueuePart {
    BridgeQueuePart::UpNext { count, row_height: ROW, read: read_of(read) }
}

/// `count` upcoming entries that the play `play` filled, of which the app read
/// those of `read`.
fn upcoming_of(play: i64, count: u32, read: &[(u32, &str)]) -> BridgeQueuePart {
    let play = Some(play);
    BridgeQueuePart::Upcoming { play, count, row_height: ROW, read: read_of(read) }
}

/// Up next's heading and the entries `ids`, each read.
fn up_next(ids: &[&str]) -> Vec<BridgeQueuePart> {
    let read: Vec<_> = (0..).zip(ids.iter().copied()).collect();
    let count = u32::try_from(ids.len()).expect("a test's lane");
    vec![heading(BridgeQueueLane::Manual), up_next_of(count, &read)]
}

/// The table at the scroll `offset` in a view `view_height` tall.
fn table(offset: f64, view_height: f64, parts: Vec<BridgeQueuePart>) -> BridgeQueueTable {
    BridgeQueueTable { offset, view_height, space_after: 8., parts }
}

/// A table at its top, in a view that shows each of its rows.
fn at_top(parts: Vec<BridgeQueuePart>) -> BridgeQueueTable {
    table(0., 600., parts)
}

fn changed(before: BridgeQueueTable, after: BridgeQueueTable) -> BridgeQueueMotion {
    match bridge_queue_motion(before, after) {
        BridgeQueueChange::Moves { motion } => motion,
        other => panic!("the change moves no row: {other:?}"),
    }
}

fn start(index: u32, below: f64, opacity: f64) -> BridgeQueueRowStart {
    BridgeQueueRowStart { index, below, opacity }
}

fn leaving(index: u32, from: f64, to: f64, opacity_to: f64) -> BridgeQueueLeavingRow {
    BridgeQueueLeavingRow { index, from, to, opacity_to }
}

#[test]
fn a_row_starts_where_it_stood() {
    let motion = changed(at_top(up_next(&["a", "b", "c"])), at_top(up_next(&["a", "c"])));
    assert_eq!(motion.spring, BridgeSpring::Rows);
    assert_eq!(motion.starts, [start(2, 50., 1.)]);
}

#[test]
fn an_unread_row_moves_with_the_nearest_read_one() {
    let context = BridgeQueueLane::Context;
    let before =
        at_top(vec![heading(context), upcoming_of(PLAY, 6, &[(0, "a"), (1, "b"), (2, "c")])]);
    let after = at_top(vec![heading(context), upcoming_of(PLAY, 5, &[(0, "b"), (1, "c")])]);
    let motion = changed(before, after);
    assert_eq!(
        motion.starts,
        [
            start(1, 50., 1.),
            start(2, 50., 1.),
            start(3, 50., 1.),
            start(4, 50., 1.),
            start(5, 50., 1.),
        ]
    );
}

#[test]
fn a_row_that_ends_off_screen_slides_to_its_place() {
    let before = table(0., 100., up_next(&["a", "b", "c", "d"]));
    let after = table(0., 100., up_next(&["b", "c", "d", "a"]));
    let motion = changed(before, after);
    assert_eq!(motion.leaving, [leaving(1, 30., 180., 1.)]);
    assert_eq!(motion.starts, [start(1, 50., 1.), start(2, 50., 1.)]);
}

#[test]
fn a_row_that_left_fades_out_in_its_place() {
    let motion = changed(at_top(up_next(&["a", "b", "c"])), at_top(up_next(&["a", "c"])));
    assert_eq!(motion.leaving, [leaving(2, 80., 80., 0.)]);
}

#[test]
fn a_new_row_fades_in_at_its_place_as_the_rows_move_apart() {
    let motion = changed(at_top(up_next(&["a", "b"])), at_top(up_next(&["a", "x", "b"])));
    assert_eq!(motion.starts, [start(2, 0., 0.), start(3, -50., 1.)]);
    assert_eq!(motion.leaving, []);
}

#[test]
fn the_dropped_row_starts_from_the_place_it_was_dragged_from() {
    let motion = changed(at_top(up_next(&["a", "b", "c"])), at_top(up_next(&["c", "a", "b"])));
    assert_eq!(motion.starts, [start(1, 100., 1.), start(2, -50., 1.), start(3, -50., 1.)]);
}

mod the_rows_show_at_once {
    use super::*;

    #[test]
    fn when_another_play_filled_the_lane() {
        let context = BridgeQueueLane::Context;
        let before = at_top(vec![heading(context), upcoming_of(PLAY, 2, &[(0, "a"), (1, "b")])]);
        let after = at_top(vec![heading(context), upcoming_of(PLAY + 1, 1, &[(0, "b")])]);
        assert_eq!(bridge_queue_motion(before, after), BridgeQueueChange::AtOnce);
    }

    #[test]
    fn on_the_first_load() {
        let before = at_top(vec![up_next_of(0, &[])]);
        let after = at_top(up_next(&["a"]));
        assert_eq!(bridge_queue_motion(before, after), BridgeQueueChange::AtOnce);
    }
}

#[test]
fn the_last_upcoming_row_leaves_on_the_spring() {
    let context = BridgeQueueLane::Context;
    let before = at_top(vec![heading(context), upcoming_of(PLAY, 1, &[(0, "a")])]);
    let motion = changed(before, at_top(Vec::new()));
    assert_eq!(motion.leaving, [leaving(0, 0., 0., 0.), leaving(1, 30., 30., 0.)]);
}

#[test]
fn a_change_that_keeps_each_row_leaves_the_rows_the_same() {
    let before = at_top(up_next(&["a", "b"]));
    let mut after = up_next(&["a", "b"]);
    after[0] = BridgeQueuePart::Heading { lane: BridgeQueueLane::Manual, height: 48. };
    assert_eq!(bridge_queue_motion(before, at_top(after)), BridgeQueueChange::SameRows);
}

#[test]
fn a_refused_removal_fades_the_row_in_again() {
    let motion = changed(at_top(up_next(&["a", "c"])), at_top(up_next(&["a", "b", "c"])));
    assert_eq!(motion.starts, [start(2, 0., 0.), start(3, -50., 1.)]);
}

#[test]
fn at_the_queues_end_the_rows_above_a_removed_row_start_above_their_places() {
    let ids = ["a", "b", "c", "d", "e"];
    // Scrolled to the end, and the table is as the list keeps its scroll top
    // past the end of the shorter content.
    let before = table(188., 100., up_next(&ids));
    let after = table(188., 100., up_next(&ids[..4]));
    let motion = changed(before, after);
    assert_eq!(motion.starts, [start(3, -50., 1.), start(4, -50., 1.)]);
    assert_eq!(motion.leaving, [leaving(5, 42., 42., 0.)]);
}

#[test]
fn a_row_from_far_off_screen_starts_where_it_stood() {
    let ids: Vec<String> = (0..60).map(|number| format!("e{number}")).collect();
    let mut ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let before = table(0., 200., up_next(&ids));
    let moved = ids.remove(50);
    ids.insert(0, moved);
    let motion = changed(before, table(0., 200., up_next(&ids)));
    assert_eq!(motion.starts[0], start(1, 2500., 1.));
}

/// At 125%, a row is `52.8_f32` points tall, and a view of 272 points at its
/// content's end over such rows starts a float's rounding above a row's top, by
/// the sums of the heights.
#[test]
fn a_row_above_the_view_by_a_rounding_error_does_not_leave() {
    let row = f64::from(52.8_f32);
    let rows = |ids: &[&str]| {
        let mut parts = up_next(ids);
        let BridgeQueuePart::UpNext { row_height, .. } = &mut parts[1] else {
            panic!("the lane's entries follow its heading");
        };
        *row_height = row;
        // Scrolled to where the second of six entries starts.
        table(HEADING + row, 272., parts)
    };
    let motion =
        changed(rows(&["a", "b", "c", "d", "e", "f"]), rows(&["a", "b", "c", "d", "e", "f", "g"]));
    assert_eq!(motion.leaving, []);
}

#[test]
fn an_entry_that_arrives_was_the_row_at_its_place() {
    let context = BridgeQueueLane::Context;
    let before = at_top(vec![heading(context), upcoming_of(PLAY, 3, &[(0, "a")])]);
    let after = at_top(vec![heading(context), upcoming_of(PLAY, 3, &[(0, "a"), (1, "b")])]);
    assert_eq!(after.rows_before(&before), [Some(0), Some(1), Some(2), Some(3)]);
}

#[test]
fn the_rows_asked_for_are_found_after_a_change() {
    let before = at_top(up_next(&["a", "b", "c"]));
    let after = at_top(up_next(&["c", "a", "d"]));
    // The heading, `b`, which left, `c` and `a`.
    assert_eq!(
        bridge_queue_rows_after(before, after, vec![0, 2, 3, 1]),
        Ok(vec![Some(0), None, Some(1), Some(2)]),
    );
}

#[test]
fn a_row_asked_for_past_the_tables_end_is_an_error() {
    let before = at_top(up_next(&["a"]));
    let after = at_top(up_next(&["a", "b"]));
    // The table before the change has the heading and `a`, so no row 2.
    let error = bridge_queue_rows_after(before, after, vec![2]).unwrap_err();
    assert_eq!(
        error,
        BridgeError::internal("row 2 is past the end of the queue's table of 2 rows"),
    );
}

#[test]
fn an_entry_in_another_ones_old_place_is_new() {
    let motion = changed(at_top(up_next(&["a", "b"])), at_top(up_next(&["a", "c"])));
    assert_eq!(motion.starts, [start(2, 0., 0.)]);
    assert_eq!(motion.leaving, [leaving(2, 80., 80., 0.)]);
}
