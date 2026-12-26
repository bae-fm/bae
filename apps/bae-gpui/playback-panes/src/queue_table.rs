//! The table of the queue's two lanes, over one variable list: the Mac's
//! `QueueTable` and `QueueTableController`.

use std::{
    cell::Cell,
    cmp::Ordering,
    collections::{BTreeSet, HashMap},
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_queue_gap,
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::ThemeSpace,
    BridgePlaybackContext, BridgePlaybackSourceKind, BridgeQueueEntry, BridgeQueueGap,
    BridgeQueueLane,
};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, PlaybackStore,
};
use bae_gpui_bae_kit_views::{
    keep_anchor, next_frame::on_next_frame, resize_run, top_anchor,
    view_work_counter::ViewWorkCounter, AnchorBounds, GpuiNotice, MovedDown, NoticeAction,
    NoticeDetails, NoticeHeading, NoticeLook, VisiblePositions, WindowAction,
};
use bae_gpui_components::GpuiQueueInsertLine;
use bae_gpui_library_kit::{clear_picks_while_shown, Dropped, ListedTrackActions, QueueActions};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, list, prelude::FluentBuilder, px, AnyElement, AnyView, App, AppContext, Bounds, Context,
    DragMoveEvent, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement, ListAlignment,
    ListOffset, ListState, ParentElement, Pixels, Point, Render, Role, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window,
};

use crate::{
    queue_entry_row::{drag_source, entry_frame, QueueEntryDrag, QueueEntryRow},
    queue_rows_shift::RowsShift,
    queue_table_layout::{ContextRows, QueueDrop, QueuePayload, QueueRow, QueueRows},
    GpuiQueuePlaceholderRow, GpuiQueueSection, QueueClear, QueueSectionKind, QueueShuffle,
};

/// How tall a listed track's row is, with the gap under it: an entry of the
/// queue, or a play of History.
pub(crate) const PITCH: Pixels = px(53.);
/// How long a removed row's place takes to close.
const MOTION: Duration = Duration::from_millis(200);

/// A reorder whose write has not returned. Its lane shows the rows it had at the
/// drop, and the dragged entry where the person dropped it.
struct Held {
    lane: BridgeQueueLane,
    /// The dragged entry's id.
    entry_id: String,
    /// The place where the drop put the dragged entry. A row of that entry at
    /// another place draws nothing.
    place: usize,
    /// How many places the lane has: one for each entry it had at the drop, and
    /// one for the drop.
    count: usize,
    /// The place of the first of `rows`.
    first: usize,
    /// The places around the screen, each an entry, or none where the lane had
    /// not read it.
    rows: Vec<Option<BridgeQueueEntry>>,
    /// The entries whose removal returned while the move was out, which `rows`
    /// still have.
    removed: BTreeSet<String>,
}

impl Held {
    fn entry(&self, place: usize) -> Option<&BridgeQueueEntry> {
        self.rows.get(place.checked_sub(self.first)?)?.as_ref()
    }
}

/// The removed row whose place closes over [`MOTION`].
struct Leaving {
    /// The removed row's item.
    index: usize,
    entry_id: String,
    began: Instant,
    /// How far up the list's scroll top moves as the queue's content gets a row
    /// shorter, which it does at the queue's end. The rows under the removed one
    /// move up by the rest of the row, and the rows above it down by this.
    scrolled: Pixels,
}

impl Leaving {
    /// How far from their end places the rows are at `now`, in whole device
    /// pixels.
    fn shift(&self, now: Instant, window: &Window) -> RowsShift {
        let phase = ((now - self.began).as_secs_f32() / MOTION.as_secs_f32()).min(1.);
        let left = 1. - gpui::ease_out_quint()(phase);
        RowsShift {
            index: self.index,
            from_index: window.pixel_snap((PITCH - self.scrolled) * left),
            before_index: window.pixel_snap(self.scrolled * left),
        }
    }
}

/// What an entry's row keeps for as long as the table shows the queue.
#[derive(Clone)]
pub(crate) struct RowHandles {
    pub(crate) menu: FocusHandle,
    pub(crate) remove: FocusHandle,
    pub(crate) anchor: AnchorBounds,
    /// The list's item that the entry's row was last drawn as.
    pub(crate) item: Rc<Cell<usize>>,
}

/// The focus of the headings' and the failure's controls.
struct TableFocus {
    clear_up_next: FocusHandle,
    clear_playing_from: FocusHandle,
    shuffle: FocusHandle,
    retry: FocusHandle,
    details: FocusHandle,
}

pub struct GpuiQueueTable<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    store: Entity<PlaybackStore>,
    actions: ListedTrackActions<H, C, E>,
    queue: Rc<QueueActions<H>>,
    images: ImageStore<I>,
    list: ListState,
    /// What the list's items stand for.
    rows: QueueRows,
    /// Reorders whose writes have not returned, one at most for each lane.
    held: Vec<Held>,
    /// The removed entries whose writes have not returned, whose rows draw
    /// nothing.
    removing: BTreeSet<String>,
    leaving: Option<Leaving>,
    /// Where the items are drawn while `leaving` closes, which each item reads
    /// as it is placed.
    shift: Rc<Cell<RowsShift>>,
    /// Whether the motion's next frame is asked for.
    frame_asked: bool,
    /// The item under the pointer, whose row keeps the hover as another entry
    /// takes its place.
    hovered: Option<usize>,
    /// The item that the drop line is drawn above; the list's length draws it
    /// under the last item.
    line: Option<usize>,
    /// Whether a context plays and whether it is shuffled, which the upcoming
    /// list was last opened for.
    opened: (bool, bool),
    handles: HashMap<String, RowHandles>,
    /// The entries' rows, by entry. A row renders only when what it shows
    /// changes.
    views: HashMap<String, Entity<QueueEntryRow<H, C, E, I>>>,
    /// The items on screen as last painted.
    painted: Range<usize>,
    focus: TableFocus,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    GpuiQueueTable<H, C, E, I>
{
    pub fn new(
        store: &Entity<PlaybackStore>,
        actions: ListedTrackActions<H, C, E>,
        queue: Rc<QueueActions<H>>,
        images: ImageStore<I>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(store, |table, _, cx| {
            table.sync(cx);
            table.follow_rows(cx);
            cx.notify();
        })
        .detach();
        let manual = store.read(cx).manual_queue().clone();
        cx.observe(&manual, |table, _, cx| {
            table.sync(cx);
            table.follow_rows(cx);
            cx.notify();
        })
        .detach();
        let status = store.read(cx).queue_status().clone();
        cx.observe(&status, |table, _, cx| {
            table.open_upcoming(cx);
            table.sync(cx);
            table.follow_rows(cx);
            cx.notify();
        })
        .detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        clear_picks_while_shown(actions.ui(), cx);
        let closed = store.clone();
        cx.on_release(move |_, cx| {
            closed.update(cx, |store, cx| store.close_upcoming(cx));
        })
        .detach();
        let focus = TableFocus {
            clear_up_next: cx.focus_handle(),
            clear_playing_from: cx.focus_handle(),
            shuffle: cx.focus_handle(),
            retry: cx.focus_handle(),
            details: cx.focus_handle(),
        };
        let mut table = Self {
            store: store.clone(),
            actions,
            queue,
            images,
            list: ListState::new(0, ListAlignment::Top, PITCH),
            rows: QueueRows::default(),
            held: Vec::new(),
            removing: BTreeSet::new(),
            leaving: None,
            shift: Rc::default(),
            frame_asked: false,
            hovered: None,
            line: None,
            opened: (false, false),
            handles: HashMap::new(),
            views: HashMap::new(),
            painted: 0..0,
            focus,
        };
        table.open_upcoming(cx);
        table.sync(cx);
        table
    }

    /// Ask the store for the context's list when a context comes or goes and
    /// when shuffle changes. The store opens the list while a context plays.
    fn open_upcoming(&mut self, cx: &mut Context<Self>) {
        let store = self.store.read(cx);
        let wanted = (store.queue_context(cx).is_some(), store.shuffled(cx));
        if wanted != self.opened {
            self.opened = wanted;
            self.queue.show_upcoming(&self.store, cx);
        }
    }

    fn rows_now(&self, cx: &App) -> QueueRows {
        let store = self.store.read(cx);
        // A lane that core counts as empty has no rows, whatever a held move
        // kept of it.
        let places = |lane, counted: usize| match self.held_move(lane) {
            Some(held) if counted > 0 => held.count,
            _ => counted,
        };
        let manual = places(BridgeQueueLane::Manual, store.up_next_count(cx) as usize);
        let context = store.shows_playing_from(cx).then(|| ContextRows {
            entries: places(BridgeQueueLane::Context, store.upcoming_positions(cx)),
            failure: store.upcoming_failure(cx).is_some(),
        });
        QueueRows { manual_header: manual > 0, manual, context }
    }

    /// The reorder of `lane` whose write is out.
    fn held_move(&self, lane: BridgeQueueLane) -> Option<&Held> {
        self.held.iter().find(|held| held.lane == lane)
    }

    /// Bring the list's items to the lanes. Each part of the table grows and
    /// shrinks at its own end, so the list keeps its scroll position, and moves
    /// it with a track of what's playing from at the top of the screen when
    /// tracks come or go above that one.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let rows = self.rows_now(cx);
        let top = self.list.logical_scroll_top();
        let track_at_top = self
            .rows
            .layout()
            .context
            .is_some_and(|(start, count)| (start..start + count).contains(&top.item_ix));
        let mut start = 0;
        for (old, new) in self.rows.parts().into_iter().zip(rows.parts()) {
            resize_run(&self.list, start..start + old, new);
            start += new;
        }
        // The list moves a top item down with rows inserted at it, and a table
        // at its top stays there.
        if top.item_ix == 0 && top.offset_in_item == px(0.) {
            self.list.scroll_to(ListOffset::default());
        }
        self.rows = rows;
        // This is for tracks that core's reads show as come or gone above the
        // screen. A held move's rows are the ones the drop left, whatever core
        // reads, and `reorder` moves the scroll for the move once its write
        // returns.
        if track_at_top && self.held_move(BridgeQueueLane::Context).is_none() {
            let anchor = self.store.read(cx).upcoming_anchor_position(cx);
            if let (Some(anchor), Some((start, _))) = (anchor, self.rows.layout().context) {
                keep_anchor(&self.list, start, anchor);
            }
        }
    }

    fn entry_at(&self, lane: BridgeQueueLane, source: usize, cx: &App) -> Option<BridgeQueueEntry> {
        let store = self.store.read(cx);
        match lane {
            BridgeQueueLane::Manual => store.manual_queue().read(cx).get(source),
            BridgeQueueLane::Context => store.upcoming_item(source, cx),
        }
        .cloned()
    }

    /// What the lane's row at `place` shows: an entry, a placeholder while the
    /// entry has not arrived, or nothing for a removed entry and for the row a
    /// held move's entry was dragged from.
    fn shown(&self, lane: BridgeQueueLane, place: usize, cx: &App) -> Shown {
        let held = self.held_move(lane);
        let entry = match held {
            Some(held) => held.entry(place).cloned(),
            None => self.entry_at(lane, place, cx),
        };
        let gone = |entry: &BridgeQueueEntry| {
            self.removing.contains(&entry.entry_id)
                || held.is_some_and(|held| {
                    held.removed.contains(&entry.entry_id)
                        || (held.entry_id == entry.entry_id && held.place != place)
                })
        };
        match entry {
            Some(entry) if gone(&entry) => Shown::Nothing,
            Some(entry) => Shown::Entry(entry),
            None => Shown::Placeholder,
        }
    }

    /// The item that shows the hover: the entry's row under the pointer, or
    /// the first one under items that draw nothing, whose place it takes.
    fn hover_row(&self, cx: &App) -> Option<usize> {
        let nothing = |index: &usize| match self.rows.row(*index) {
            Some(QueueRow::Item { lane, place }) => {
                matches!(self.shown(lane, place, cx), Shown::Nothing)
            }
            _ => false,
        };
        let row = (self.hovered?..self.rows.len()).find(|index| !nothing(index))?;
        matches!(self.rows.row(row), Some(QueueRow::Item { .. })).then_some(row)
    }

    /// Read the context's tracks around the rows on screen. While a move in
    /// what's playing from is out, core keeps no top row for it: the rows are
    /// the ones the drop left, in places core's order does not have.
    fn hold(&mut self, visible: Range<usize>, cx: &mut Context<Self>) {
        self.painted = visible.clone();
        let Some((start, count)) = self.rows.layout().context else { return };
        let (first, end) = (visible.start.max(start), visible.end.min(start + count));
        if first < end {
            let anchor = match self.held_move(BridgeQueueLane::Context) {
                Some(_) => None,
                None => top_anchor(&self.list, start),
            };
            self.store.update(cx, |store, cx| {
                store.hold_upcoming(first - start..end - start, anchor, cx);
            });
        }
    }

    /// Take the row of the entry `entry_id`, the list's item `item`, out at
    /// once and ask core to remove the entry.
    pub(crate) fn remove(
        &mut self,
        entry_id: String,
        item: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.removing.insert(entry_id.clone());
        self.follow_rows(cx);
        cx.notify();
        if !cx.reduce_motion() {
            self.start_motion(item, entry_id.clone(), window, cx);
        }
        let table = cx.entity();
        let returned = entry_id.clone();
        self.queue.remove_entry(entry_id, window, cx, move |cx| {
            // The rows show what is stored again, so an entry whose removal
            // failed comes back.
            table.update(cx, |table, cx| {
                table.removing.remove(&returned);
                // The rows that a held move kept still have the entry.
                for held in &mut table.held {
                    held.removed.insert(returned.clone());
                }
                table.follow_rows(cx);
                cx.notify();
            });
        });
    }

    /// Close the place of the removed entry's row, item `index`, from the next
    /// draw on.
    fn start_motion(
        &mut self,
        index: usize,
        entry_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The list's scroll top moves up as far as it is past the most it can be
        // once the content is a row shorter. The list measures a row past the
        // viewport, so away from the queue's end the most is past the scroll top.
        let top = -self.list.scroll_px_offset_for_scrollbar().y;
        let most = self.list.max_offset_for_scrollbar().y;
        let scrolled = (top - (most - PITCH).max(px(0.))).max(px(0.));
        let began = cx.background_executor().now();
        let leaving = Leaving { index, entry_id, began, scrolled };
        self.shift.set(leaving.shift(began, window));
        self.leaving = Some(leaving);
        self.ask_frame(window, cx);
    }

    /// Ask for the motion's next frame, once however many removals move rows.
    fn ask_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.frame_asked, true) {
            return;
        }
        let table = cx.weak_entity();
        on_next_frame(window, cx, "Move the rows under a removed row", move |window, cx| {
            // A table that has gone has no rows to move.
            table.update_unless_released(cx, |table, cx| table.step_motion(window, cx));
        });
    }

    /// Move the rows to where they are at this frame, and draw only when they
    /// reach another device pixel.
    fn step_motion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.frame_asked = false;
        let Some(leaving) = &self.leaving else { return };
        let shift = leaving.shift(cx.background_executor().now(), window);
        if self.shift.replace(shift) != shift {
            cx.notify();
        }
        if shift.from_index == px(0.) && shift.before_index == px(0.) {
            self.leaving = None;
        } else {
            self.ask_frame(window, cx);
        }
    }

    /// Ask core to move the dragged entry to `gap` of its lane, and show it
    /// above the list's item `line`, where the person dropped it, until the
    /// write returns. Core moves nothing for an entry that has left the lane.
    fn reorder(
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
        // Before the write goes out, so core has no row kept from before the
        // drop to follow to where the move puts it.
        self.hold(self.painted.clone(), cx);
        self.follow_rows(cx);
        cx.notify();
        let table = cx.entity();
        let entry_id = drag.entry.entry_id.clone();
        self.queue.reorder_entry(entry_id, gap, window, cx, move |from, cx| {
            table.update(cx, |table, cx| {
                // When core moved the entry, the item it was dragged from, which
                // drew nothing, leaves the list, and the items under it move up
                // one while their rows stay where they are on screen.
                if let Some(from) = from {
                    let from = usize::try_from(from).expect("a place in a lane fits a usize");
                    // The drop put a place above those from its own on.
                    let left = start + from + usize::from(from >= place);
                    let top = table.list.logical_scroll_top();
                    // With the top item below the one that leaves, the scroll
                    // moves up with the rows. Past the lane's end, at item
                    // `start + count`, the list's splice moves it.
                    if left < top.item_ix && top.item_ix <= start + count {
                        table.list.scroll_to(ListOffset { item_ix: top.item_ix - 1, ..top });
                    }
                    if let Some(hovered) = table.hovered.filter(|hovered| left < *hovered) {
                        table.hovered = Some(hovered - 1);
                    }
                }
                table.held.retain(|held| held.lane != lane);
                table.sync(cx);
                table.follow_rows(cx);
                cx.notify();
            });
        });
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
        Held { lane, entry_id, place, count, first, rows, removed: BTreeSet::new() }
    }

    /// Whether a row of `lane` may start a drag: while a reorder of the lane or
    /// any removal is out, the rows' places are not core's.
    fn can_drag(&self, lane: BridgeQueueLane) -> bool {
        self.removing.is_empty() && self.held.iter().all(|held| held.lane != lane)
    }

    /// Up next's gap `gap`, a place among its rows, as core's insert takes it:
    /// the number of entries above it. A removed entry's row draws nothing and
    /// counts as none.
    fn up_next_position(&self, gap: usize, cx: &App) -> u32 {
        let entries = (0..gap)
            .filter(|place| {
                !matches!(self.shown(BridgeQueueLane::Manual, *place, cx), Shown::Nothing)
            })
            .count();
        u32::try_from(entries).expect("Up next's length is a u32")
    }

    /// The item before whose gap a pointer at `y` is.
    fn gap_at(&self, y: Pixels) -> usize {
        let mut index = self.list.logical_scroll_top().item_ix;
        while let Some(bounds) = self.list.bounds_for_item(index) {
            if y < bounds.center().y {
                break;
            }
            index += 1;
        }
        index
    }

    /// What `payload` does dropped over the gap before item `gap`, and the item
    /// that the drop line is drawn above. While a move of an Up next row is out,
    /// Up next takes no tracks: its rows may not be the stored ones, so a place
    /// among them names no place in Up next.
    fn drop_at(&self, payload: QueuePayload, gap: usize) -> Option<(QueueDrop, usize)> {
        let moving = self.held_move(BridgeQueueLane::Manual).is_some();
        self.rows
            .layout()
            .drop(payload, gap)
            .filter(|(drop, _)| !(moving && matches!(drop, QueueDrop::Insert { .. })))
    }

    /// The gap between the rows of `drag`'s lane around the lane's place
    /// `place`, as the table draws them, which a drop of the dragged entry
    /// there names. None when the drop moves nothing: a row beside the gap is
    /// the dragged entry's own, or neither row beside it has been read.
    fn gap_between(&self, drag: &QueueEntryDrag, place: usize, cx: &App) -> Option<BridgeQueueGap> {
        let (_, count) = self.rows.layout().lane(drag.lane)?;
        let entry_id = |place| match self.shown(drag.lane, place, cx) {
            Shown::Entry(entry) => Some(entry.entry_id),
            Shown::Placeholder | Shown::Nothing => None,
        };
        let above = place.checked_sub(1).and_then(entry_id);
        let below = (place < count).then(|| entry_id(place)).flatten();
        let dragged = Some(&drag.entry.entry_id);
        if above.as_ref() == dragged || below.as_ref() == dragged {
            return None;
        }
        bridge_queue_gap(above, below)
    }

    /// Draw the drop line where a drop of `drag`, or of tracks from elsewhere
    /// without one, would change the queue.
    fn drag_over(
        &mut self,
        drag: Option<&QueueEntryDrag>,
        pointer: Point<Pixels>,
        bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let payload =
            drag.map_or(QueuePayload::Tracks, |drag| QueuePayload::Entry { lane: drag.lane });
        let line = bounds
            .contains(&pointer)
            .then(|| self.drop_at(payload, self.gap_at(pointer.y)))
            .flatten()
            .filter(|(drop, _)| match (drop, drag) {
                (QueueDrop::Reorder { gap }, Some(drag)) => {
                    self.gap_between(drag, *gap, cx).is_some()
                }
                _ => true,
            })
            .map(|(_, line)| line);
        if self.line != line {
            self.line = line;
            cx.notify();
        }
    }

    fn drop_entry(&mut self, drag: &QueueEntryDrag, window: &mut Window, cx: &mut Context<Self>) {
        self.line = None;
        cx.notify();
        if !self.queue.takes(drag) {
            tracing::warn!(
                entry = %drag.entry.entry_id,
                "Skipped a dropped queue entry: its drag began in a library that has closed or in another library"
            );
            return;
        }
        let payload = QueuePayload::Entry { lane: drag.lane };
        let gap = self.gap_at(window.mouse_position().y);
        match self.drop_at(payload, gap) {
            Some((QueueDrop::Reorder { gap }, line)) => {
                if let Some(gap) = self.gap_between(drag, gap, cx) {
                    self.reorder(drag, gap, line, window, cx);
                }
            }
            Some((QueueDrop::Insert { gap }, _)) => {
                let tracks = vec![drag.entry.track.track_id.clone()];
                self.queue.insert_tracks(tracks, self.up_next_position(gap, cx), window, cx);
            }
            None => {}
        }
    }

    fn drop_from_elsewhere(
        &mut self,
        dropped: Dropped,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.line = None;
        cx.notify();
        let gap = self.gap_at(window.mouse_position().y);
        if let Some((QueueDrop::Insert { gap }, _)) = self.drop_at(QueuePayload::Tracks, gap) {
            self.queue.insert_dropped(&dropped, self.up_next_position(gap, cx), window, cx);
        }
    }

    fn hover(&mut self, index: usize, over: bool, cx: &mut Context<Self>) {
        self.hovered =
            if over { Some(index) } else { self.hovered.filter(|hovered| *hovered != index) };
        // Each item says for itself whether the pointer is on it, so the rows
        // hear where the hover shows once they all have.
        let table = cx.entity();
        cx.defer(move |cx| {
            table.update(cx, |table, cx| table.follow_rows(cx));
        });
    }

    /// Bring the rows on screen to what the table has of their entries, and let
    /// the other rows go: a row that comes on screen again is made with what the
    /// table has then.
    fn follow_rows(&mut self, cx: &mut Context<Self>) {
        let hover = self.hover_row(cx);
        let painted = self.painted.start..self.painted.end.min(self.rows.len());
        let shown: Vec<_> = painted
            .filter_map(|index| {
                let Some(QueueRow::Item { lane, place }) = self.rows.row(index) else {
                    return None;
                };
                let Shown::Entry(entry) = self.shown(lane, place, cx) else { return None };
                let view = self.views.get(&entry.entry_id)?.clone();
                Some((view, index, lane, entry))
            })
            .collect();
        let mut views = HashMap::new();
        for (view, index, lane, entry) in shown {
            view.update(cx, |row, cx| row.show(&entry, lane, hover == Some(index), cx));
            views.insert(entry.entry_id, view);
        }
        self.views = views;
    }

    fn item(
        &mut self,
        index: usize,
        positions: &VisiblePositions,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let row = self.rows.row(index).expect("the list has one item for each of the rows");
        let content = match row {
            QueueRow::Header(lane) => self.heading(lane, cx),
            QueueRow::Item { lane, place } => self.entry(index, lane, place, cx),
            QueueRow::Failure => self.failure(cx),
        };
        let theme = self.actions.theme().read(cx).theme();
        let count = self.rows.len();
        let last = index + 1 == count;
        let line = self.line.filter(|_| cx.has_active_drag());
        let shift = self.shift.clone();
        // The list lays out for where the motion ends, and no view reads how far the motion is.
        let content = MovedDown::new(content, move |_| shift.get().down(index));
        let drop_line = || div().absolute().left_0().right_0();
        // The hover is heard over the item's box, where the motion of a removal
        // ends, so that it stays as the rows move under the pointer. This box is
        // beside the content: GPUI knows a row by the ids above it, and an index
        // among them would render each row again as its item's index changes.
        let under_pointer =
            div().id(("queue-item", index)).absolute().inset_0().on_hover(
                cx.listener(move |table, over: &bool, _, cx| table.hover(index, *over, cx)),
            );
        div()
            .relative()
            .w_full()
            .when(last, |item| item.pb(ThemeSpace::RELATED))
            .child(content)
            .when(line == Some(index), |item| {
                item.child(drop_line().top_0().child(GpuiQueueInsertLine::element(theme)))
            })
            .when(last && line == Some(count), |item| {
                let under = drop_line().bottom(ThemeSpace::RELATED);
                item.child(under.child(GpuiQueueInsertLine::element(theme)))
            })
            .child(positions.marker(index..index + 1))
            .child(under_pointer)
            .into_any_element()
    }

    fn heading(&mut self, lane: BridgeQueueLane, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.actions.theme().read(cx).theme();
        let store = self.store.read(cx);
        let strings = self.actions.strings().read(cx);
        let (title, count, focus) = match lane {
            BridgeQueueLane::Manual => (
                SharedString::from(text!(strings, Localizable, "Up next").into_owned()),
                store.up_next_count(cx) as usize,
                &self.focus.clear_up_next,
            ),
            BridgeQueueLane::Context => (
                context_heading(
                    store.queue_context(cx).expect("the context lane has a context"),
                    strings,
                ),
                store.upcoming_total(cx),
                &self.focus.clear_playing_from,
            ),
        };
        let queue = self.queue.clone();
        let clear: WindowAction = Rc::new(move |window, cx| queue.clear(lane, window, cx));
        let shuffle = (lane == BridgeQueueLane::Context).then(|| {
            let queue = self.queue.clone();
            QueueShuffle {
                on: store.shuffled(cx),
                focus: &self.focus.shuffle,
                set: Rc::new(move |on, window: &mut Window, cx: &mut App| {
                    queue.set_shuffle(on, window, cx);
                }),
            }
        });
        let clear = (count > 0).then_some(QueueClear { lane, focus, clear });
        let section =
            GpuiQueueSection { title, kind: QueueSectionKind::Lane { clear, shuffle }, theme };
        div().px(ThemeSpace::RELATED).child(section.element(strings, cx)).into_any_element()
    }

    fn entry(
        &mut self,
        index: usize,
        lane: BridgeQueueLane,
        place: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let entry = match self.shown(lane, place, cx) {
            Shown::Nothing => return div().into_any_element(),
            Shown::Placeholder => {
                let theme = self.actions.theme().read(cx).theme();
                let placeholder = GpuiQueuePlaceholderRow { theme }.element();
                return entry_frame().child(placeholder).into_any_element();
            }
            Shown::Entry(entry) => entry,
        };
        // A removed row that is drawn again is back in its lane, with no place
        // left to close. The items are placed after each of them is built, so
        // this draw has them all where the list laid them out.
        if self.leaving.as_ref().is_some_and(|leaving| leaving.entry_id == entry.entry_id) {
            self.leaving = None;
            self.shift.set(RowsShift::default());
        }
        let handles = self
            .handles
            .entry(entry.entry_id.clone())
            .or_insert_with(|| RowHandles {
                menu: cx.focus_handle().tab_stop(true),
                remove: cx.focus_handle(),
                anchor: AnchorBounds::default(),
                item: Rc::default(),
            })
            .clone();
        handles.item.set(index);
        let drag = self.can_drag(lane).then(|| self.queue.entry_drag(lane, entry.clone()));
        let id = ElementId::Name(format!("queue-place-{}", entry.entry_id).into());
        let view = self.row_view(index, lane, entry, handles, cx);
        div()
            .id(id)
            .debug_selector(move || format!("queue-row-{index}"))
            .w_full()
            .h(PITCH)
            .when_some(drag, |place, drag| {
                let (actions, images) = (self.actions.clone(), self.images.clone());
                drag_source(place, drag, actions, images, self.list.clone())
            })
            .child(AnyView::from(view).cached(StyleRefinement::default().w_full().h(PITCH)))
            .into_any_element()
    }

    /// The view of the entry's row, made when the entry has none.
    fn row_view(
        &mut self,
        index: usize,
        lane: BridgeQueueLane,
        entry: BridgeQueueEntry,
        handles: RowHandles,
        cx: &mut Context<Self>,
    ) -> Entity<QueueEntryRow<H, C, E, I>> {
        if let Some(view) = self.views.get(&entry.entry_id) {
            return view.clone();
        }
        let hover = self.hover_row(cx) == Some(index);
        let (actions, queue) = (self.actions.clone(), self.queue.clone());
        let images = self.images.clone();
        let table = cx.weak_entity();
        let entry_id = entry.entry_id.clone();
        let view = cx.new(|cx| {
            QueueEntryRow::new(actions, queue, images, table, entry, lane, handles, hover, cx)
        });
        self.views.insert(entry_id, view.clone());
        view
    }

    /// The row that says reading the context's tracks failed, with Details and
    /// Retry.
    fn failure(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.actions.theme().read(cx).theme();
        let strings = self.actions.strings().read(cx);
        let error = self
            .store
            .read(cx)
            .upcoming_failure(cx)
            .expect("the failure row shows while the read has failed");
        let title =
            SharedString::from(text!(strings, Core, "ui.queue.upcoming_failed").into_owned());
        let heading =
            NoticeHeading::Titled { title: title.clone(), advice: None, listed: Vec::new() };
        let mut notice = GpuiNotice::new(
            "queue-upcoming-failure",
            heading,
            StatusTone::Danger,
            NoticeLook::Centered(Default::default()),
        );
        if let Some(shown) = error.display_error(strings) {
            let (queue, store) = (self.queue.clone(), self.store.clone());
            notice.action = NoticeAction::retry(
                &shown,
                "queue-upcoming-retry",
                &self.focus.retry,
                strings,
                move |_, cx| queue.retry_upcoming(&store, cx),
            );
            notice.details = NoticeDetails::alert_titled(
                self.actions.stack().downgrade(),
                self.actions.strings().clone(),
                self.focus.details.clone(),
                &shown,
                title,
            );
        }
        div()
            .px(ThemeSpace::INLINE)
            .py(ThemeSpace::GROUP)
            .child(notice.element(theme, strings, cx))
            .into_any_element()
    }
}

/// What a lane's item shows.
enum Shown {
    Entry(BridgeQueueEntry),
    /// An entry that has not arrived.
    Placeholder,
    /// An entry that is removed.
    Nothing,
}

/// The heading of what the context plays from.
fn context_heading(context: &BridgePlaybackContext, strings: &Strings) -> SharedString {
    match (&context.kind, &context.source_title) {
        (BridgePlaybackSourceKind::Release, Some(title)) => {
            text!(strings, Queue, "Playing from · %@", title)
        }
        (BridgePlaybackSourceKind::Release, None) => text!(strings, Queue, "Playing from"),
        (BridgePlaybackSourceKind::Tracks, _) => text!(strings, Queue, "These tracks"),
        (BridgePlaybackSourceKind::Library, _) => text!(strings, Queue, "Your library"),
    }
    .into_owned()
    .into()
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for GpuiQueueTable<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let table = cx.entity();
        let held = table.clone();
        let positions = VisiblePositions::new(self.rows.len(), move |visible, cx| {
            held.update(cx, |table, cx| table.hold(visible.positions, cx));
        });
        let items = list(self.list.clone(), move |index, _, cx| {
            table.update(cx, |table, cx| table.item(index, &positions, cx))
        });
        let view = div()
            .id("queue-table")
            .size_full()
            .role(Role::List)
            .on_drag_move(cx.listener(|table, event: &DragMoveEvent<QueueEntryDrag>, _, cx| {
                let drag = event.drag(cx).clone();
                table.drag_over(Some(&drag), event.event.position, event.bounds, cx);
            }))
            .on_drop(cx.listener(|table, drag: &QueueEntryDrag, window, cx| {
                table.drop_entry(drag, window, cx);
            }));
        let (moved, dropped) = (cx.weak_entity(), cx.weak_entity());
        let view = Dropped::follow_on(view, move |bounds, pointer, cx| {
            // A released table draws no line.
            moved.update_unless_released(cx, |table, cx| {
                table.drag_over(None, pointer, bounds, cx);
            });
        });
        Dropped::take_on(view, move |what, window, cx| {
            // A released table takes no drop.
            dropped.update_unless_released(cx, |table, cx| {
                table.drop_from_elsewhere(what, window, cx)
            });
        })
        .child(items.size_full())
    }
}
