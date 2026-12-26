//! What the queue table's rows are: the Mac's `QueueTableRow`.

use bae_gpui_bae_kit::{BridgeQueueLane, BridgeQueueLaneRows, BridgeQueueLayout};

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

    /// Where `lane`'s entries start and how many there are; `None` without the
    /// lane.
    pub(crate) fn lane(&self, lane: BridgeQueueLane) -> Option<(usize, usize)> {
        match lane {
            BridgeQueueLane::Manual => Some(self.manual_lane()),
            BridgeQueueLane::Context => self.context_lane(),
        }
    }

    fn manual_lane(&self) -> (usize, usize) {
        let [manual_header, manual, ..] = self.parts();
        (manual_header, manual)
    }

    fn context_lane(&self) -> Option<(usize, usize)> {
        let [manual_header, manual, context_header, context, _] = self.parts();
        self.context.is_some().then_some((manual_header + manual + context_header, context))
    }

    /// Where each lane's entries are, as the bridge takes it to answer a drop.
    pub(crate) fn layout(&self) -> BridgeQueueLayout {
        let lane_rows = |(start, count)| BridgeQueueLaneRows {
            start: bridge_place(start),
            count: bridge_place(count),
        };
        BridgeQueueLayout {
            manual: lane_rows(self.manual_lane()),
            context: self.context_lane().map(lane_rows),
        }
    }
}

/// A place among the rows of the table or of a lane, or a count of them, as the
/// bridge takes it.
pub(crate) fn bridge_place(place: usize) -> u32 {
    u32::try_from(place).expect("a place among the queue's rows fits a u32")
}
