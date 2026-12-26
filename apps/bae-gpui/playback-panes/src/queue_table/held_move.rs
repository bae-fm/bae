//! The table's reorders: the rows it shows while a move's write is out, the
//! row that the scroll keeps meanwhile, and how the move's return shows.

use std::{cmp::Ordering, collections::BTreeSet, ops::Range};

use bae_gpui_bae_kit::{BridgeQueueEntry, BridgeQueueGap, BridgeQueueLane};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls, LibrarySessionHandle, ListAnchor};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{px, App, Context, EntityId, ListOffset, Pixels, Window};

use super::{GpuiQueueTable, QueueEntryDrag, QueueRow, QueueRows, Shown, PITCH};

/// A reorder whose write has not returned. Its lane shows the rows it had at the
/// drop, and the dragged entry where the person dropped it.
pub(super) struct Held {
    lane: HeldLane,
    /// The dragged entry's id.
    pub(super) entry_id: String,
    /// The place where the drop put the dragged entry. A row of that entry at
    /// another place draws nothing.
    pub(super) place: usize,
    /// How many places the lane has: one for each entry it had at the drop, and
    /// one for the drop.
    pub(super) count: usize,
    /// The place of the first of `rows`.
    first: usize,
    /// The places around the screen, each an entry, or none where the lane had
    /// not read it.
    rows: Vec<Option<BridgeQueueEntry>>,
    /// The entries whose removal returned while the move was out, which `rows`
    /// still have.
    pub(super) removed: BTreeSet<String>,
}

/// The lane of a held move, with what finds its rows in core's order.
#[derive(Clone, Copy)]
enum HeldLane {
    /// Up next is read whole, and core moves no row that the table keeps.
    Manual,
    /// What's playing from, with its open list at the drop and how far down
    /// core had moved the rows that list kept.
    Context { list: EntityId, moved: i64 },
}

impl Held {
    fn lane(&self) -> BridgeQueueLane {
        match self.lane {
            HeldLane::Manual => BridgeQueueLane::Manual,
            HeldLane::Context { .. } => BridgeQueueLane::Context,
        }
    }

    pub(super) fn entry(&self, place: usize) -> Option<&BridgeQueueEntry> {
        self.rows.get(place.checked_sub(self.first)?)?.as_ref()
    }

    /// How many of the rows that core had at the drop are above `place`, which
    /// counts the drop's own place.
    pub(super) fn place_at_drop(&self, place: usize) -> usize {
        place - usize::from(place > self.place)
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    GpuiQueueTable<H, C, E, I>
{
    /// The reorder of `lane` whose write is out.
    pub(super) fn held_move(&self, lane: BridgeQueueLane) -> Option<&Held> {
        self.held.iter().find(|held| held.lane() == lane)
    }

    /// How many places down core has moved the rows of `held`'s lane since the
    /// drop.
    fn moved_since_drop(&self, held: &Held, cx: &App) -> isize {
        let HeldLane::Context { list, moved } = held.lane else { return 0 };
        match self.store.read(cx).upcoming_moves(cx) {
            Some((open, now)) if open == list => {
                isize::try_from(now - moved).expect("a move within a list fits an isize")
            }
            // A list that has replaced the drop's one has the tracks in an order
            // of its own, so each row is at the place it had.
            _ => 0,
        }
    }

    /// The place in core's read of the row that `held`'s lane shows at `place`,
    /// counted up from the first row from there down that has an entry the
    /// person did not drag, since a placeholder has no entry to search for. The
    /// search for that entry is a screen's rows each side of its row's place at
    /// the drop moved as far as core has moved its kept rows since. A move
    /// shifts the rows between its ends alone, so that sum is not every row's.
    /// With no such row within a screen, or with its entry not read there, the
    /// row at `place` is at its own summed place.
    pub(super) fn core_place(&self, held: &Held, place: usize, cx: &App) -> usize {
        let moved = self.moved_since_drop(held, cx);
        let summed = |place| held.place_at_drop(place).saturating_add_signed(moved);
        let screen = self.painted.len();
        // That row's place in the table, how many drawn rows are from `place`
        // down to it, and its entry.
        let under = (place..place + screen)
            .map(|at| (at, self.shown(held.lane(), at, cx)))
            .filter(|(_, shown)| !matches!(shown, Shown::Nothing))
            .enumerate()
            .find_map(|(between, (at, shown))| match shown {
                Shown::Entry(entry) if at != held.place => Some((at, between, entry)),
                _ => None,
            });
        under
            .and_then(|(at, between, entry)| {
                let near = summed(at);
                (near.saturating_sub(screen)..=near + screen)
                    .find(|read| {
                        self.entry_at(held.lane(), *read, cx)
                            .is_some_and(|read| read.entry_id == entry.entry_id)
                    })
                    .map(|read| read.saturating_sub(between))
            })
            .unwrap_or_else(|| summed(place))
    }

    /// How many drawn items the item `to` is under the item `from`, negative
    /// when it is above.
    fn drawn_between(&self, from: usize, to: usize, cx: &App) -> isize {
        let drawn = |items: Range<usize>| {
            let count = items.filter(|index| !self.draws_nothing(*index, cx)).count();
            isize::try_from(count).expect("a list's length fits an isize")
        };
        if from <= to {
            drawn(from..to)
        } else {
            -drawn(to..from)
        }
    }

    /// The item that is `rows` drawn items under the item `from`, or above it
    /// when `rows` is negative.
    fn drawn_from(&self, from: usize, rows: isize, cx: &App) -> Option<usize> {
        let drawn = |index: &usize| !self.draws_nothing(*index, cx);
        match usize::try_from(rows) {
            Ok(rows) => (from..self.rows.len()).filter(drawn).nth(rows),
            Err(_) => (0..from).rev().filter(drawn).nth(rows.unsigned_abs() - 1),
        }
    }

    /// The first row of `lane` from the top of the screen that draws and that
    /// the person did not drag, which the scroll keeps where it is: its place
    /// among the lane's rows in the table, and how far under the top it is. None
    /// while the top item is no row of the lane.
    pub(super) fn kept_row(&self, lane: BridgeQueueLane, cx: &App) -> Option<ListAnchor> {
        let (start, count) = self.rows.layout().lane(lane)?;
        let top = self.list.logical_scroll_top();
        let dragged = self.held_move(lane).map(|held| held.place);
        let mut offset = -top.offset_in_item;
        for place in top.item_ix.checked_sub(start)?..count {
            if matches!(self.shown(lane, place, cx), Shown::Nothing) {
                continue;
            }
            if dragged != Some(place) {
                return Some(ListAnchor { position: place, offset });
            }
            offset += PITCH;
        }
        None
    }

    /// Scroll so that the entry's row at the list's item `item` is `offset`
    /// under the top of the screen, at most a row under it.
    pub(super) fn scroll_row_to(&self, item: usize, offset: Pixels, cx: &App) {
        if offset <= px(0.) {
            self.list.scroll_to(ListOffset { item_ix: item, offset_in_item: -offset });
            return;
        }
        // The list scrolls to no place above an item's top, so the drawn item
        // above goes on top. An entry's row is PITCH tall before the list has
        // measured it, and the list has measured a heading that was scrolled
        // past.
        let above = (0..item)
            .rev()
            .find(|index| !self.draws_nothing(*index, cx))
            .expect("a heading is above each lane's rows");
        if matches!(self.rows.row(above), Some(QueueRow::Item { .. })) {
            self.list.scroll_to(ListOffset { item_ix: above, offset_in_item: PITCH - offset });
        } else {
            self.list.scroll_to(ListOffset { item_ix: item, offset_in_item: px(0.) });
            self.list.scroll_by(-offset);
        }
    }

    /// Ask core to move the dragged entry to `gap` of its lane, and show it
    /// above the list's item `line`, where the person dropped it, until the
    /// write returns. Core moves nothing for an entry that has left the lane.
    pub(super) fn reorder(
        &mut self,
        drag: &QueueEntryDrag,
        gap: BridgeQueueGap,
        line: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lane = drag.lane;
        let (start, count) =
            self.rows.layout().lane(lane).expect("a drop moves a row of a lane the table has");
        let place = line - start;
        let held = self.keep(&drag.entry, lane, (start, count), place, cx);
        self.held.push(held);
        self.sync(cx);
        // Before the write goes out, so core follows a row that the person did
        // not drag, not one kept from before the drop, which may be the dragged
        // one.
        self.hold(self.painted.clone(), cx);
        self.follow_rows(cx);
        cx.notify();
        let table = cx.entity();
        let entry_id = drag.entry.entry_id.clone();
        self.queue.reorder_entry(entry_id, gap, window, cx, move |from, cx| {
            table.update(cx, |table, cx| {
                match from {
                    // Core counts no moves of Up next's rows, so the scroll
                    // goes by the place that core says the entry had.
                    Some(from) if lane == BridgeQueueLane::Manual => {
                        let from = usize::try_from(from).expect("a place in a lane fits a usize");
                        table.end_move_from((start, count), place, from, cx);
                    }
                    _ => table.end_move_in_place(lane, cx),
                }
                table.follow_rows(cx);
                cx.notify();
            });
        });
    }

    /// Show Up next's rows as stored once its move has moved the entry from
    /// the place `from`. The lane's `count` rows start at item `start`, and the
    /// drop put a place at `place`.
    fn end_move_from(
        &mut self,
        (start, count): (usize, usize),
        place: usize,
        from: usize,
        cx: &mut Context<Self>,
    ) {
        // The item that the entry was dragged from, which drew nothing, leaves
        // the list, and the items under it move up one while their rows stay
        // where they are on screen. The drop put a place above those from its
        // own on.
        let left = start + from + usize::from(from >= place);
        let top = self.list.logical_scroll_top();
        // With the top item below the one that leaves, the scroll moves up with
        // the rows. Past the lane's end, at item `start + count`, the list's
        // splice moves it.
        if left < top.item_ix && top.item_ix <= start + count {
            self.list.scroll_to(ListOffset { item_ix: top.item_ix - 1, ..top });
        }
        if let Some(hovered) = self.hovered.filter(|hovered| left < *hovered) {
            self.hovered = Some(hovered - 1);
        }
        self.held.retain(|held| held.lane() != BridgeQueueLane::Manual);
        self.sync(cx);
    }

    /// Show `lane`'s rows as stored once its move has returned, with the first
    /// row on screen that the person did not drag as far from the top as it
    /// was, and the hover as many drawn rows from that one.
    fn end_move_in_place(&mut self, lane: BridgeQueueLane, cx: &mut Context<Self>) {
        let index = self
            .held
            .iter()
            .position(|held| held.lane() == lane)
            .expect("a move that returns is held");
        let kept = self.kept_row(lane, cx);
        let kept_item =
            |rows: &QueueRows, place| rows.layout().lane(lane).map(|(start, _)| start + place);
        let from = kept
            .and_then(|kept| kept_item(&self.rows, kept.position))
            .unwrap_or_else(|| self.list.logical_scroll_top().item_ix);
        let hover = self.hover_row(cx).map(|row| self.drawn_between(from, row, cx));
        let kept = kept.map(|kept| {
            let position = self.core_place(&self.held[index], kept.position, cx);
            ListAnchor { position, ..kept }
        });
        self.held.remove(index);
        self.sync(cx);
        let kept = kept.and_then(|kept| Some((kept_item(&self.rows, kept.position)?, kept.offset)));
        if let Some((item, offset)) = kept {
            self.scroll_row_to(item, offset, cx);
        }
        if let Some(rows) = hover {
            let from = kept.map_or_else(|| self.list.logical_scroll_top().item_ix, |kept| kept.0);
            self.hovered = self.drawn_from(from, rows, cx);
        }
    }

    /// The places of `lane` around the screen as a drop of `entry` at `place`
    /// leaves them: the screen's, and as many again above and below. The lane's
    /// `count` rows start at item `start`, and the drop adds a place to them.
    fn keep(
        &self,
        entry: &BridgeQueueEntry,
        lane: BridgeQueueLane,
        (start, count): (usize, usize),
        place: usize,
        cx: &App,
    ) -> Held {
        let count = count + 1;
        let screen = self.painted.len();
        let first = self.painted.start.saturating_sub(screen).max(start) - start;
        let end = (self.painted.end + screen).min(start + count).saturating_sub(start);
        let row = |at: usize| match at.cmp(&place) {
            Ordering::Less => self.entry_at(lane, at, cx),
            Ordering::Equal => Some(entry.clone()),
            Ordering::Greater => self.entry_at(lane, at - 1, cx),
        };
        let rows = (first..end).map(row).collect();
        let entry_id = entry.entry_id.clone();
        let lane = match lane {
            BridgeQueueLane::Manual => HeldLane::Manual,
            BridgeQueueLane::Context => {
                let (list, moved) =
                    self.store.read(cx).upcoming_moves(cx).expect(
                        "a dropped row of what's playing from is of the open upcoming list",
                    );
                HeldLane::Context { list, moved }
            }
        };
        Held { lane, entry_id, place, count, first, rows, removed: BTreeSet::new() }
    }

    /// Whether a row of `lane` may start a drag: while a reorder of the lane or
    /// any removal is out, the rows' places are not core's.
    pub(super) fn can_drag(&self, lane: BridgeQueueLane) -> bool {
        self.removing.is_empty() && self.held.iter().all(|held| held.lane() != lane)
    }
}
