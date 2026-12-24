//! What the queue table's rows are and what a drag over them does: the Mac's
//! `QueueTableRow` and `QueueTableLayout`.

use bae_gpui_bae_kit::BridgeQueueLane;

/// One lane's items: one for each of the lane's entries and, while a reorder's
/// write is out, one more for the moved entry, above the entry it was dropped
/// above. The table draws nothing for the moved entry where the lane's rows
/// have it, so the lane shows the move whether or not core's rows do yet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LaneItems {
    count: usize,
    /// The index of the lane's entry that the moved entry shows above, which is
    /// `count` below the last entry.
    moved: Option<usize>,
}

/// What one of a lane's items shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneItem {
    /// The lane's entry at this index.
    Entry(usize),
    /// The entry of the reorder whose write is out.
    Moved,
}

impl LaneItems {
    /// A lane of `count` entries, with a moved entry dropped in the gap
    /// `moved`; a lane that has since lost entries shows it last.
    pub fn new(count: usize, moved: Option<usize>) -> Self {
        Self { count, moved: moved.map(|gap| gap.min(count)) }
    }

    pub(crate) fn len(&self) -> usize {
        self.count + usize::from(self.moved.is_some())
    }

    /// What the lane's item `at` shows.
    pub fn item(&self, at: usize) -> LaneItem {
        match self.moved {
            Some(gap) if at == gap => LaneItem::Moved,
            Some(gap) if at > gap => LaneItem::Entry(at - 1),
            _ => LaneItem::Entry(at),
        }
    }
}

/// One row of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QueueRow {
    Header(BridgeQueueLane),
    Item {
        lane: BridgeQueueLane,
        item: LaneItem,
    },
    /// The read of the context's tracks failed.
    Failure,
}

/// The context lane's rows under its heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ContextRows {
    pub(crate) entries: LaneItems,
    /// A row after the entries says that reading them failed.
    pub(crate) failure: bool,
}

/// The table's rows: Up next's heading and entries, then the context's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct QueueRows {
    /// Up next has a heading only while it holds entries.
    pub(crate) manual_header: bool,
    pub(crate) manual: LaneItems,
    pub(crate) context: Option<ContextRows>,
}

impl QueueRows {
    /// How many rows each part has: a heading, entries, a heading, entries and
    /// the failure.
    pub(crate) fn parts(&self) -> [usize; 5] {
        [
            usize::from(self.manual_header),
            self.manual.len(),
            usize::from(self.context.is_some()),
            self.context.map_or(0, |context| context.entries.len()),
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
        if let Some(at) = within(manual) {
            let item = self.manual.item(at);
            return Some(QueueRow::Item { lane: BridgeQueueLane::Manual, item });
        }
        if within(context_header).is_some() {
            return Some(QueueRow::Header(BridgeQueueLane::Context));
        }
        if let Some(at) = within(context) {
            let item = self.context?.entries.item(at);
            return Some(QueueRow::Item { lane: BridgeQueueLane::Context, item });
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
    /// Move a row of its lane, dropped in the lane's gap `gap`, to index `to`.
    Reorder { lane: BridgeQueueLane, to: usize, gap: usize },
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
                Some((QueueDrop::Reorder { lane, to, gap }, line))
            }
        }
    }
}
