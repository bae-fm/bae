//! The table's reorders: the rows it shows while a move's write is out, the
//! row that the scroll keeps meanwhile, and how the move's return shows.

use std::{cmp::Ordering, collections::BTreeSet, ops::Range};

use bae_gpui_bae_kit::{
    bridge_queue_row_kept_at_return, bridge_queue_row_to_keep, bridge_queue_top_row,
    BridgeQueueEntry, BridgeQueueGap, BridgeQueueLane, BridgeQueueLaneAtDrop, BridgeQueueTopRow,
};
use bae_gpui_bae_kit_services::{DrawnListPlace, ImageCore, LibraryCalls, LibrarySessionHandle};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{px, App, Context, EntityId, ListOffset, Pixels, Window};

use super::{bridge_place, GpuiQueueTable, QueueEntryDrag, QueueRow, QueueRows, Shown};

/// The list that the table's rows of what's playing from were read from.
#[derive(Clone, Copy)]
pub(super) struct DrawnContext {
    /// Names the list.
    list: EntityId,
    /// The list's `top_row_moved_by` as the rows were read, when each row's
    /// source was its place in the list.
    moved_since: i64,
    /// The play that filled the rows.
    play: Option<i64>,
}

impl DrawnContext {
    /// The place in this list of the track at `source`, with the list's sum as
    /// the rows were read.
    fn place(self, source: usize) -> DrawnListPlace {
        DrawnListPlace { row: source, moved_since: self.moved_since }
    }
}

/// What the table tells the upcoming list about the track it can keep in place.
pub(super) enum QueueTopTrack {
    /// The first one the table reports from, on screen.
    OnScreen {
        place: DrawnListPlace,
        /// How many rows the table reports from that one: a screen for the row
        /// kept from a drop, which can be anywhere on screen, else the rows
        /// from that one to the screen's end.
        rows: usize,
        /// How far under the top of the screen the table keeps it; None while
        /// the table keeps none.
        offset: Option<Pixels>,
    },
    /// The one kept at a drop whose write has not returned, which the person
    /// scrolled off screen.
    OffScreen(DrawnListPlace),
}

/// A lane's rows while a reorder's write is out: as the drop left them, and the
/// dragged entry where the person dropped it.
pub(super) struct HeldRows {
    lane: HeldLane,
    /// The id of the entry that the drop moved.
    pub(super) dragged: String,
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

/// The lane of a held move.
#[derive(Clone, Copy)]
enum HeldLane {
    /// Up next is read whole, and core moves no row that the table keeps.
    Manual,
    /// What's playing from.
    Context {
        /// What the lane's rows were read from at the drop.
        drawn: DrawnContext,
        /// The place at the drop of the row that the table keeps until the
        /// write returns, which core follows from the drop on. None with each
        /// place taken.
        kept: Option<u32>,
    },
}

impl HeldRows {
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

    /// The places that `rows` cover: around the screen at the drop.
    fn places_around(&self) -> Range<usize> {
        self.first..self.first + self.rows.len()
    }

    /// The place among the table's rows of the row that core had at `at_drop`.
    fn table_place(&self, at_drop: usize) -> usize {
        at_drop + usize::from(at_drop >= self.place)
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    GpuiQueueTable<H, C, E, I>
{
    /// The reorder of `lane` whose write is out.
    pub(super) fn held_move(&self, lane: BridgeQueueLane) -> Option<&HeldRows> {
        self.held.iter().find(|held| held.lane() == lane)
    }

    /// The play that filled the rows of what's playing from that the table
    /// shows: the one at the drop while a move in it is out.
    pub(super) fn shown_play(&self, cx: &App) -> Option<i64> {
        let at_drop = self.held.iter().find_map(|held| match held.lane {
            HeldLane::Context { drawn, .. } => Some(drawn),
            HeldLane::Manual => None,
        });
        match at_drop {
            Some(drawn) => drawn.play,
            None => self.store.read(cx).upcoming_play(cx),
        }
    }

    /// `lane` as it was at the drop of its move that is out, or as it is with
    /// none, with the places that the drop or a removal took among the table's
    /// `places` of it.
    fn lane_at_drop(
        &self,
        lane: BridgeQueueLane,
        places: Range<usize>,
        cx: &App,
    ) -> Option<BridgeQueueLaneAtDrop> {
        let (_, count) = self.rows.lane(lane)?;
        let held = self.held_move(lane);
        // The drop's own place is one more than the lane had. A lane that core
        // counts as empty has no places.
        let count = held.map_or(count, |_| count.saturating_sub(1));
        let taken = places
            .filter(|place| {
                held.is_none_or(|held| held.place != *place)
                    && matches!(self.shown(lane, *place, cx), Shown::Nothing)
            })
            .map(|place| bridge_place(held.map_or(place, |held| held.place_at_drop(place))))
            .collect();
        Some(BridgeQueueLaneAtDrop { count: bridge_place(count), taken })
    }

    /// The place among the lane's rows of the top item, while it is a row of
    /// `lane`.
    fn place_on_top(&self, lane: BridgeQueueLane) -> Option<usize> {
        let (start, count) = self.rows.lane(lane)?;
        let place = self.list.logical_scroll_top().item_ix.checked_sub(start)?;
        (place < count).then_some(place)
    }

    /// The place at the drop to keep as `held`'s move goes out.
    fn row_to_keep(&self, held: &HeldRows, cx: &App) -> Option<u32> {
        let (start, _) = self.rows.lane(held.lane())?;
        let lane = self.lane_at_drop(held.lane(), held.places_around(), cx)?;
        let top = self.list.logical_scroll_top().item_ix.saturating_sub(start);
        bridge_queue_row_to_keep(lane, bridge_place(held.place_at_drop(top)))
    }

    /// What [`bridge_queue_top_row`] says to report of what's playing from while
    /// the items `visible` are on screen. None while no list is open, and when
    /// it says none.
    pub(super) fn top_track(&self, visible: &Range<usize>, cx: &App) -> Option<QueueTopTrack> {
        let lane = BridgeQueueLane::Context;
        let (start, count) = self.rows.lane(lane)?;
        let (list, moved) = self.store.read(cx).upcoming_moves(cx)?;
        let held = self.held_move(lane);
        // The list that the drop's rows were read from, and the place kept from
        // the drop. The rows of a list replaced since say nothing of the new
        // one.
        let from_drop = held.and_then(|held| match held.lane {
            HeldLane::Context { drawn, kept } if drawn.list == list => Some((drawn, kept)),
            _ => None,
        });
        let at_drop = |place| held.map_or(place, |held| held.place_at_drop(place));
        let first = visible.start.max(start) - start;
        let end = visible.end.min(start + count).saturating_sub(start);
        let places = held.map_or(first..end, HeldRows::places_around);
        let top_row = bridge_queue_top_row(
            self.lane_at_drop(lane, places, cx)?,
            from_drop.and_then(|(_, kept)| kept),
            bridge_place(at_drop(first)),
            bridge_place(at_drop(end)),
            self.place_on_top(lane).is_some(),
        )?;
        let in_list = |place: u32| match from_drop {
            Some((drawn, _)) => drawn.place(place as usize),
            // No move is out, or the list has replaced the drop's one and has
            // none of the moves since that drop.
            None => DrawnListPlace { row: place as usize, moved_since: moved },
        };
        let under_top = |row: u32| {
            let row = row as usize;
            let row = held.map_or(row, |held| held.table_place(row));
            self.under_top(start + row, cx)
        };
        Some(match top_row {
            BridgeQueueTopRow::KeptOnScreen { place, row } => QueueTopTrack::OnScreen {
                place: in_list(place),
                rows: visible.len(),
                offset: Some(under_top(row)),
            },
            BridgeQueueTopRow::KeptOffScreen { place } => QueueTopTrack::OffScreen(in_list(place)),
            BridgeQueueTopRow::Other { place, table_keeps } => QueueTopTrack::OnScreen {
                place: in_list(place),
                rows: at_drop(end) - place as usize,
                offset: table_keeps.then(|| under_top(place)),
            },
        })
    }

    /// How far under the top of the screen the list's item `item` is, negative
    /// above it, while an entry's row is on top: the rows from there to `item`
    /// are then entries', each [`Self::row_height`] tall.
    fn under_top(&self, item: usize, cx: &App) -> Pixels {
        let top = self.list.logical_scroll_top();
        self.row_height() * self.drawn_between(top.item_ix, item, cx) as f32 - top.offset_in_item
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

    /// Scroll so that the entry's row at the list's item `item` is `offset`
    /// under the top of the screen, above it when `offset` is negative.
    pub(super) fn scroll_row_to(&self, mut item: usize, mut offset: Pixels, cx: &App) {
        // Whole rows of the offset are steps from one drawn entry's row to the
        // next.
        let row = self.row_height();
        while offset <= -row {
            let Some(under) = self.drawn_from(item, 1, cx) else { break };
            item = under;
            offset += row;
        }
        while offset > row {
            let above = (0..item).rev().find(|index| !self.draws_nothing(*index, cx));
            let Some(above) =
                above.filter(|above| matches!(self.rows.row(*above), Some(QueueRow::Item { .. })))
            else {
                break;
            };
            item = above;
            offset -= row;
        }
        if offset <= px(0.) {
            self.list.scroll_to(ListOffset { item_ix: item, offset_in_item: -offset });
            return;
        }
        // The list scrolls to no place above an item's top, so the drawn item
        // above goes on top. The offset into an entry's row holds before the list
        // has measured that row, which it then finds that tall, and the list has
        // measured a heading that was scrolled past.
        let above = (0..item)
            .rev()
            .find(|index| !self.draws_nothing(*index, cx))
            .expect("a heading is above each lane's rows");
        if matches!(self.rows.row(above), Some(QueueRow::Item { .. })) {
            self.list.scroll_to(ListOffset { item_ix: above, offset_in_item: row - offset });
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
            self.rows.lane(lane).expect("a drop moves a row of a lane the table has");
        let place = line - start;
        let from = self.handles.get(&drag.entry.entry_id).expect("a dragged row was drawn");
        self.motion.read_dragged_row(lane, &drag.entry.entry_id, from.item.get(), start);
        let held = self.keep(&drag.entry, lane, (start, count), place, cx);
        self.held.push(held);
        self.sync(cx);
        let held = self.held.len() - 1;
        if let HeldLane::Context { drawn, .. } = self.held[held].lane {
            let kept = self.row_to_keep(&self.held[held], cx);
            self.held[held].lane = HeldLane::Context { drawn, kept };
        }
        // Before the write goes out, so core follows the row kept from the drop,
        // not one kept from before it, which may be the dragged one.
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

    /// Show `lane`'s rows as stored once its move has returned. While a row of
    /// the lane is on top, the row kept from the drop, on screen or not, ends as
    /// far from the top as it is now, and the hover as many drawn rows from that
    /// one. With no row of the lane on top, or in a list that has replaced the
    /// drop's one, the table keeps its offset.
    fn end_move_in_place(&mut self, lane: BridgeQueueLane, cx: &mut Context<Self>) {
        let index = self
            .held
            .iter()
            .position(|held| held.lane() == lane)
            .expect("a move that returns is held");
        let kept = self.row_kept_at_return(&self.held[index], cx);
        let kept_item = |rows: &QueueRows, place| rows.lane(lane).map(|(start, _)| start + place);
        let kept = kept.and_then(|(now, after)| Some((kept_item(&self.rows, now)?, after)));
        let from = kept.map_or_else(|| self.list.logical_scroll_top().item_ix, |kept| kept.0);
        let hover = self.hover_row(cx).map(|row| self.drawn_between(from, row, cx));
        let kept = kept.map(|(now, after)| (after, self.under_top(now, cx)));
        self.held.remove(index);
        self.sync(cx);
        let kept = kept.and_then(|(after, offset)| Some((kept_item(&self.rows, after)?, offset)));
        if let Some((item, offset)) = kept {
            self.scroll_row_to(item, offset, cx);
        }
        if let Some(rows) = hover {
            let from = kept.map_or_else(|| self.list.logical_scroll_top().item_ix, |kept| kept.0);
            self.hovered = self.drawn_from(from, rows, cx);
        }
    }

    /// The row that the return of `held`'s move keeps where it is: its place
    /// among the lane's rows as the table shows them, and its place once the
    /// lane shows what is stored. None while the top item is no row of the lane,
    /// and for a list that has replaced the drop's one.
    fn row_kept_at_return(&self, held: &HeldRows, cx: &App) -> Option<(usize, usize)> {
        let lane = self.lane_at_drop(held.lane(), held.places_around(), cx)?;
        let top = self.place_on_top(held.lane()).map(|top| bridge_place(held.place_at_drop(top)));
        match held.lane {
            // The move failed or moved nothing, so each row is where the drop
            // found it.
            HeldLane::Manual => {
                let stays = bridge_queue_row_kept_at_return(lane, None, top)?;
                Some((held.table_place(stays.row as usize), stays.place as usize))
            }
            HeldLane::Context { drawn, kept } => {
                let (list, moved) = self.store.read(cx).upcoming_moves(cx)?;
                if list != drawn.list {
                    return None;
                }
                let stays = bridge_queue_row_kept_at_return(lane, kept, top)?;
                let place = drawn.place(stays.place as usize);
                Some((held.table_place(stays.row as usize), place.row_moved_by(moved)))
            }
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
    ) -> HeldRows {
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
        let dragged = entry.entry_id.clone();
        let lane = match lane {
            BridgeQueueLane::Manual => HeldLane::Manual,
            BridgeQueueLane::Context => {
                let store = self.store.read(cx);
                let (list, moved_since) = store
                    .upcoming_moves(cx)
                    .expect("a dropped row of what's playing from is of the open upcoming list");
                let play = store.upcoming_play(cx);
                HeldLane::Context { drawn: DrawnContext { list, moved_since, play }, kept: None }
            }
        };
        HeldRows { lane, dragged, place, count, first, rows, removed: BTreeSet::new() }
    }

    /// Whether a row of `lane` may start a drag: while a reorder of the lane or
    /// any removal is out, the rows' places are not core's.
    pub(super) fn can_drag(&self, lane: BridgeQueueLane) -> bool {
        self.removing.is_empty() && self.held.iter().all(|held| held.lane() != lane)
    }
}
