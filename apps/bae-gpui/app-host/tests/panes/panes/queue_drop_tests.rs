//! What a drag over the queue does: the Mac's `QueueDropTests`.

use bae_gpui_bae_kit::BridgeQueueLane;
use bae_gpui_playback_panes::{QueueDrop, QueuePayload, QueueRowMove, QueueTableLayout};

/// A heading, three Up next rows, a heading, four context rows.
const LAYOUT: QueueTableLayout =
    QueueTableLayout { manual_start: 1, manual_count: 3, context: Some((5, 4)) };

fn row(lane: BridgeQueueLane, from: usize) -> QueuePayload {
    QueuePayload::Entry { lane, from }
}

fn reorder(lane: BridgeQueueLane, from: usize, to: usize, count: usize) -> QueueDrop {
    QueueDrop::Reorder { lane, movement: QueueRowMove { from, to, count } }
}

#[test]
fn manual_reorder() {
    // The line is over the gap before the third row.
    assert_eq!(
        LAYOUT.drop(row(BridgeQueueLane::Manual, 0), 3),
        Some((reorder(BridgeQueueLane::Manual, 0, 1, 3), 3))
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
        Some((reorder(BridgeQueueLane::Context, 0, 3, 4), 9))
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
    assert_eq!(below, Some(reorder(BridgeQueueLane::Manual, 0, 2, 3)));
}

#[test]
fn external_tracks() {
    let within = LAYOUT.drop(QueuePayload::Tracks, 2).map(|(drop, _)| drop);
    assert_eq!(within, Some(QueueDrop::Insert { gap: 1 }));
    assert_eq!(LAYOUT.drop(QueuePayload::Tracks, 6), None);
}

#[test]
fn move_reads_each_slot() {
    let down = QueueRowMove { from: 1, to: 3, count: 5 };
    assert_eq!((0..5).map(|slot| down.source(slot)).collect::<Vec<_>>(), [0, 2, 3, 1, 4]);
    let up = QueueRowMove { from: 3, to: 1, count: 5 };
    assert_eq!((0..5).map(|slot| up.source(slot)).collect::<Vec<_>>(), [0, 3, 1, 2, 4]);
}
