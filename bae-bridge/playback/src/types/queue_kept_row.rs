//! Which row the desktop queue keeps in place while a move waits for core.
//! Places are a lane's own, from 0.

/// A lane as it was at the drop of the move that waits. With no move out, the
/// lane as it is.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeQueueLaneAtDrop {
    /// How many places the lane had.
    pub count: u32,
    /// The places that the drop or a removal took, of those near the screen and
    /// the kept row.
    pub taken: Vec<u32>,
}

impl BridgeQueueLaneAtDrop {
    fn first_not_taken(&self, mut places: impl Iterator<Item = u32>) -> Option<u32> {
        places.find(|place| !self.taken.contains(place))
    }

    /// The row that stands for the one kept at `kept`: that one, or the first
    /// after it when it was taken.
    fn standing_for(&self, kept: u32) -> Option<u32> {
        self.first_not_taken(kept..self.count)
    }
}

/// What the queue reports to core about the rows it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueueTopRow {
    /// The row kept from the drop, on screen. `place` is the kept place, which
    /// core's moves count from, and `row` the place of the row that stands for
    /// it.
    KeptOnScreen { place: u32, row: u32 },
    /// The row kept from the drop, which the person scrolled off screen.
    KeptOffScreen { place: u32 },
    /// With no row kept from a drop, a row on screen.
    Other { place: u32, table_keeps: bool },
}

/// The row that stays where it is as a move returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeQueueReturnRow {
    /// The place of the row on screen.
    pub row: u32,
    /// The place that core's moves count from: the kept one, which another row
    /// may stand for, or `row`.
    pub place: u32,
}

/// The place to keep at a drop: the first one from `top`, the place at the top
/// of the screen, down that was not taken, else the last one above it. None
/// when each place was taken.
#[uniffi::export]
pub fn bridge_queue_row_to_keep(lane: BridgeQueueLaneAtDrop, top: u32) -> Option<u32> {
    lane.first_not_taken(top..lane.count)
        .or_else(|| lane.first_not_taken((0..top.min(lane.count)).rev()))
}

/// What to report to core: the row kept from the drop while a row stands for
/// it, else the first one on screen that was not taken. The table keeps that one
/// while a row of the lane is on top (`row_on_top`), since a heading or another
/// lane's row on top stays in place as the lane's rows move under it. With each
/// place on screen taken, the first one on screen, which the table does not
/// keep. None with no row to report.
#[uniffi::export]
pub fn bridge_queue_top_row(
    lane: BridgeQueueLaneAtDrop,
    kept: Option<u32>,
    on_screen_start: u32,
    on_screen_end: u32,
    row_on_top: bool,
) -> Option<BridgeQueueTopRow> {
    let on_screen = on_screen_start..on_screen_end;
    if let Some((place, row)) = kept.and_then(|place| Some((place, lane.standing_for(place)?))) {
        return Some(if on_screen.contains(&row) {
            BridgeQueueTopRow::KeptOnScreen { place, row }
        } else {
            BridgeQueueTopRow::KeptOffScreen { place }
        });
    }
    if on_screen.is_empty() {
        return None;
    }
    Some(match lane.first_not_taken(on_screen) {
        Some(place) => BridgeQueueTopRow::Other { place, table_keeps: row_on_top },
        None => BridgeQueueTopRow::Other { place: on_screen_start, table_keeps: false },
    })
}

/// The row that a move's return keeps where it is: the one that stands for the
/// row kept at `kept`, else the first one from `top`, the place at the top of
/// the screen, that was not taken. None while the top row is no row of the lane
/// (`top` is None).
#[uniffi::export]
pub fn bridge_queue_row_kept_at_return(
    lane: BridgeQueueLaneAtDrop,
    kept: Option<u32>,
    top: Option<u32>,
) -> Option<BridgeQueueReturnRow> {
    let top = top?;
    if let Some((place, row)) = kept.and_then(|place| Some((place, lane.standing_for(place)?))) {
        return Some(BridgeQueueReturnRow { row, place });
    }
    let row = lane.first_not_taken(top..lane.count)?;
    Some(BridgeQueueReturnRow { row, place: row })
}

#[cfg(test)]
#[path = "queue_kept_row_tests.rs"]
mod tests;
