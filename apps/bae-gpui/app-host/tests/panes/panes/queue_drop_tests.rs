//! What a drag over the queue does: the Mac's `QueueDropTests`.

use bae_gpui_bae_kit::BridgeQueueLane;
use bae_gpui_playback_panes::{LaneItem, LaneItems, QueueDrop, QueuePayload, QueueTableLayout};

/// A heading, three Up next rows, a heading, four context rows.
const LAYOUT: QueueTableLayout =
    QueueTableLayout { manual_start: 1, manual_count: 3, context: Some((5, 4)) };

fn row(lane: BridgeQueueLane, from: usize) -> QueuePayload {
    QueuePayload::Entry { lane, from }
}

fn reorder(lane: BridgeQueueLane, to: usize, gap: usize) -> QueueDrop {
    QueueDrop::Reorder { lane, to, gap }
}

#[test]
fn manual_reorder() {
    // The line is over the gap before the third row.
    assert_eq!(
        LAYOUT.drop(row(BridgeQueueLane::Manual, 0), 3),
        Some((reorder(BridgeQueueLane::Manual, 1, 2), 3))
    );
}

#[test]
fn stays() {
    let above = LAYOUT.drop(row(BridgeQueueLane::Manual, 1), 2).map(|(drop, _)| drop);
    let below = LAYOUT.drop(row(BridgeQueueLane::Manual, 1), 3).map(|(drop, _)| drop);
    assert_eq!(above, Some(QueueDrop::Stay));
    assert_eq!(below, Some(QueueDrop::Stay));
}

#[test]
fn clamps_to_the_lane() {
    assert_eq!(
        LAYOUT.drop(row(BridgeQueueLane::Context, 0), 100),
        Some((reorder(BridgeQueueLane::Context, 3, 4), 9))
    );
}

#[test]
fn context_row_into_manual() {
    let within = LAYOUT.drop(row(BridgeQueueLane::Context, 2), 3).map(|(drop, _)| drop);
    assert_eq!(within, Some(QueueDrop::Insert { gap: 2 }));
    // Past the Up next rows, over the context heading, it goes last.
    let end = LAYOUT.drop(row(BridgeQueueLane::Context, 2), 4).map(|(drop, _)| drop);
    assert_eq!(end, Some(QueueDrop::Insert { gap: 3 }));
}

#[test]
fn manual_row_stays_in_its_lane() {
    let below = LAYOUT.drop(row(BridgeQueueLane::Manual, 0), 7).map(|(drop, _)| drop);
    assert_eq!(below, Some(reorder(BridgeQueueLane::Manual, 2, 3)));
}

#[test]
fn external_tracks() {
    let within = LAYOUT.drop(QueuePayload::Tracks, 2).map(|(drop, _)| drop);
    assert_eq!(within, Some(QueueDrop::Insert { gap: 1 }));
    assert_eq!(LAYOUT.drop(QueuePayload::Tracks, 6), None);
}

#[test]
fn move_reads_each_slot() {
    use LaneItem::{Entry, Moved};
    let items = |gap| {
        let lane = LaneItems::new(5, Some(gap));
        (0..6).map(|at| lane.item(at)).collect::<Vec<_>>()
    };
    // Dropped above the fifth entry, and above the second.
    assert_eq!(items(4), [Entry(0), Entry(1), Entry(2), Entry(3), Moved, Entry(4)]);
    assert_eq!(items(1), [Entry(0), Moved, Entry(1), Entry(2), Entry(3), Entry(4)]);
    // A lane that has lost entries since shows the moved one last.
    assert_eq!(LaneItems::new(2, Some(4)).item(2), Moved);
}
