//! What the queue table's rows are and what a drag over them does: the Mac's
//! `QueueTableRow` and `QueueTableLayout`.

use bae_gpui_bae_kit::BridgeQueueLane;

/// One row of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QueueRow {
    Header(BridgeQueueLane),
    /// The lane's row at this place, counted from the lane's first.
    Item {
        lane: BridgeQueueLane,
        place: usize,
    },
    /// The read of the context's tracks failed.
    Failure,
}

/// The context lane's rows under its heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ContextRows {
    pub(crate) entries: usize,
    /// A row after the entries says that reading them failed.
    pub(crate) failure: bool,
}

/// The table's rows: Up next's heading and entries, then the context's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct QueueRows {
    /// Up next has a heading only while it holds entries.
    pub(crate) manual_header: bool,
    pub(crate) manual: usize,
    pub(crate) context: Option<ContextRows>,
}

impl QueueRows {
    /// How many rows each part has: a heading, entries, a heading, entries and
    /// the failure.
    pub(crate) fn parts(&self) -> [usize; 5] {
        [
            usize::from(self.manual_header),
            self.manual,
            usize::from(self.context.is_some()),
            self.context.map_or(0, |context| context.entries),
            usize::from(self.context.is_some_and(|context| context.failure)),
        ]
    }

    pub(crate) fn len(&self) -> usize {
        self.parts().iter().sum()
    }

    pub(crate) fn row(&self, index: usize) -> Option<QueueRow> {
        let [manual_header, manual, context_header, context, failure] = self.parts();
        let mut index = index;
        let mut within = |count: usize| {
            let found = (index < count).then_some(index);
            index = index.saturating_sub(count);
            found
        };
        if within(manual_header).is_some() {
            return Some(QueueRow::Header(BridgeQueueLane::Manual));
        }
        if let Some(place) = within(manual) {
            return Some(QueueRow::Item { lane: BridgeQueueLane::Manual, place });
        }
        if within(context_header).is_some() {
            return Some(QueueRow::Header(BridgeQueueLane::Context));
        }
        if let Some(place) = within(context) {
            return Some(QueueRow::Item { lane: BridgeQueueLane::Context, place });
        }
        within(failure).map(|_| QueueRow::Failure)
    }

    /// Where each lane's entries start and how many there are.
    pub(crate) fn layout(&self) -> QueueTableLayout {
        let [manual_header, manual, context_header, context, _] = self.parts();
        QueueTableLayout {
            manual_start: manual_header,
            manual_count: manual,
            context: self
                .context
                .is_some()
                .then_some((manual_header + manual + context_header, context)),
        }
    }
}

/// What a drag over the queue carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueuePayload {
    /// A row of a lane, at index `from` among the lane's rows.
    Entry { lane: BridgeQueueLane, from: usize },
    /// Tracks, or albums that core orders, dragged from elsewhere in bae.
    Tracks,
}

/// What the person's drag over the queue would do if dropped at a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueDrop {
    /// Move a row of its lane to index `to`.
    Reorder { lane: BridgeQueueLane, to: usize },
    /// Put tracks in Up next before its row `gap`.
    Insert { gap: usize },
    /// The row would stay where it is.
    Stay,
}

/// What the table's rows are made of: where each lane's entries start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueTableLayout {
    /// The first Up next row, and how many there are.
    pub manual_start: usize,
    pub manual_count: usize,
    /// The first context row, and how many there are; `None` without a context
    /// lane.
    pub context: Option<(usize, usize)>,
}

impl QueueTableLayout {
    /// The first row of `lane`, and how many it has; `None` without the lane.
    pub(crate) fn lane(&self, lane: BridgeQueueLane) -> Option<(usize, usize)> {
        match lane {
            BridgeQueueLane::Manual => Some((self.manual_start, self.manual_count)),
            BridgeQueueLane::Context => self.context,
        }
    }

    /// What `payload` dropped over the gap before table row `proposed` does,
    /// and the table row the drop line is drawn before; `None` when the drop
    /// goes nowhere.
    pub fn drop(&self, payload: QueuePayload, proposed: usize) -> Option<(QueueDrop, usize)> {
        let manual_end = self.manual_start + self.manual_count;
        let manual_gap = proposed.saturating_sub(self.manual_start).min(self.manual_count);
        let insert = (QueueDrop::Insert { gap: manual_gap }, self.manual_start + manual_gap);
        match payload {
            QueuePayload::Tracks => (proposed <= manual_end).then_some(insert),
            QueuePayload::Entry { lane, from } => {
                if lane == BridgeQueueLane::Context && proposed <= manual_end {
                    return Some(insert);
                }
                let (start, count) = self.lane(lane)?;
                let gap = proposed.saturating_sub(start).min(count);
                let line = start + gap;
                if gap == from || gap == from + 1 {
                    return Some((QueueDrop::Stay, line));
                }
                let to = if gap > from { gap - 1 } else { gap };
                Some((QueueDrop::Reorder { lane, to }, line))
            }
        }
    }
}

/// The place that the row at place `after` had before a move of one row from
/// place `from` to place `to`.
pub(crate) fn place_before_move(after: usize, from: usize, to: usize) -> usize {
    if after == to {
        from
    } else if (from..to).contains(&after) {
        after + 1
    } else if to < after && after <= from {
        after - 1
    } else {
        after
    }
}
