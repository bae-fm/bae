//! What the queue table's rows are and what a drag over them does: the Mac's
//! `QueueTableRow`, `QueueRowMove` and `QueueTableLayout`.

use bae_gpui_bae_kit::BridgeQueueLane;

/// One row of a lane moved from index `from` to slot `to`, the rest keeping
/// their order around it: the only reorder a drag makes. A lane's order while a
/// reorder's write is out is this move, read one slot at a time, so it costs
/// the same however many rows the lane has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueRowMove {
    pub from: usize,
    pub to: usize,
    /// The lane's row count the move was made over; a lane of another length no
    /// longer has these slots.
    pub count: usize,
}

impl QueueRowMove {
    /// The index of the row shown at `slot`.
    pub fn source(&self, slot: usize) -> usize {
        let Self { from, to, .. } = *self;
        if slot == to {
            from
        } else if (from..to).contains(&slot) {
            slot + 1
        } else if to < from && (to + 1..=from).contains(&slot) {
            slot - 1
        } else {
            slot
        }
    }

    /// The slot that shows the row at index `source`.
    fn slot(&self, source: usize) -> usize {
        Self { from: self.to, to: self.from, count: self.count }.source(source)
    }
}

/// The rows one lane shows: its entries in the order of a reorder whose write
/// is out, without the entries the person removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct LaneRows {
    count: usize,
    movement: Option<QueueRowMove>,
    /// The slots of the removed entries, in order.
    hidden: Vec<usize>,
}

impl LaneRows {
    /// A lane of `count` entries, `movement` made over it, leaving out the
    /// entries at the `removed` indices.
    pub(crate) fn new(count: usize, movement: Option<QueueRowMove>, removed: &[usize]) -> Self {
        let movement = movement.filter(|movement| movement.count == count);
        let mut hidden: Vec<usize> = removed
            .iter()
            .map(|source| movement.map_or(*source, |movement| movement.slot(*source)))
            .collect();
        hidden.sort_unstable();
        Self { count, movement, hidden }
    }

    pub(crate) fn len(&self) -> usize {
        self.count - self.hidden.len()
    }

    /// The index in the lane of the entry that the lane's row `row` shows.
    pub(crate) fn source(&self, row: usize) -> usize {
        let slot = self.hidden.iter().fold(row, |slot, hidden| slot + usize::from(*hidden <= slot));
        self.movement.map_or(slot, |movement| movement.source(slot))
    }
}

/// One row of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QueueRow {
    Header(BridgeQueueLane),
    /// The entry at index `source` of `lane`.
    Entry {
        lane: BridgeQueueLane,
        source: usize,
    },
    /// The read of the context's tracks failed.
    Failure,
}

/// The table's rows: Up next's heading and entries, then the context's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct QueueRows {
    /// Up next has a heading only while it holds entries.
    pub(crate) manual_header: bool,
    pub(crate) manual: LaneRows,
    pub(crate) context: Option<LaneRows>,
    /// A row after the context's entries says that reading them failed.
    pub(crate) failure: bool,
}

impl QueueRows {
    /// How many rows each part has: a heading, entries, a heading, entries and
    /// the failure.
    pub(crate) fn parts(&self) -> [usize; 5] {
        [
            usize::from(self.manual_header),
            self.manual.len(),
            usize::from(self.context.is_some()),
            self.context.as_ref().map_or(0, LaneRows::len),
            usize::from(self.context.is_some() && self.failure),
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
        if let Some(row) = within(manual) {
            let source = self.manual.source(row);
            return Some(QueueRow::Entry { lane: BridgeQueueLane::Manual, source });
        }
        if within(context_header).is_some() {
            return Some(QueueRow::Header(BridgeQueueLane::Context));
        }
        if let Some(row) = within(context) {
            let source = self.context.as_ref()?.source(row);
            return Some(QueueRow::Entry { lane: BridgeQueueLane::Context, source });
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
    /// Move a row of its lane.
    Reorder { lane: BridgeQueueLane, movement: QueueRowMove },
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
                let (start, count) = match lane {
                    BridgeQueueLane::Manual => (self.manual_start, self.manual_count),
                    BridgeQueueLane::Context => self.context?,
                };
                let gap = proposed.saturating_sub(start).min(count);
                let line = start + gap;
                if gap == from || gap == from + 1 {
                    return Some((QueueDrop::Stay, line));
                }
                let to = if gap > from { gap - 1 } else { gap };
                let movement = QueueRowMove { from, to, count };
                Some((QueueDrop::Reorder { lane, movement }, line))
            }
        }
    }
}
