//! The table of the queue's two lanes, over one variable list: the Mac's
//! `QueueTable` and `QueueTableController`.

use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    ops::Range,
    rc::Rc,
};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_queue_drop, bridge_queue_move_gap,
    bridge_words::{LocalizedFailure, StatusTone},
    diagnostics::AppBug,
    strings::Strings,
    text,
    theme::ThemeSpace,
    BridgeError, BridgePlaybackContext, BridgePlaybackSourceKind, BridgeQueueDrop,
    BridgeQueueEntry, BridgeQueueGap, BridgeQueueLane, BridgeQueuePayload,
    BridgeQueueRowUnderPointer,
};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, PlaybackStore,
};
use bae_gpui_bae_kit_views::{
    resize_run, view_work_counter::ViewWorkCounter, AnchorBounds, Faded, GpuiNotice, MovedDown,
    NoticeAction, NoticeDetails, NoticeHeading, NoticeLook, VisiblePositions, WindowAction,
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
    queue_table_layout::{bridge_place, ContextRows, QueueRow, QueueRows},
    GpuiQueuePlaceholderRow, GpuiQueueSection, QueueClear, QueueSectionKind, QueueShuffle,
};

mod held_move;
mod motion;
mod row_springs;
mod rows_over_list;

use held_move::{HeldRows, QueueTopTrack};
use motion::QueueMotion;
use rows_over_list::RowsOverList;

/// How tall a listed track's row is, with the gap under it: an entry of the
/// queue, or a play of History.
pub(crate) const PITCH: Pixels = px(53.);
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
    /// How tall the list draws an entry's row: [`PITCH`] as a whole number of
    /// the window's device pixels. None until the table first draws.
    row_height: Option<Pixels>,
    /// What the list's items stand for.
    rows: QueueRows,
    /// Reorders whose writes have not returned, one at most for each lane.
    held: Vec<HeldRows>,
    /// The removed entries whose writes have not returned, whose rows draw
    /// nothing.
    removing: BTreeSet<String>,
    motion: QueueMotion<Entity<QueueEntryRow<H, C, E, I>>>,
    /// Takes a bug in how the table's rows move.
    report_bug: Rc<dyn Fn(AppBug)>,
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
        report_bug: Rc<dyn Fn(AppBug)>,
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
            row_height: None,
            rows: QueueRows::default(),
            held: Vec::new(),
            removing: BTreeSet::new(),
            motion: QueueMotion::default(),
            report_bug,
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
        // A lane that core gives no entries has no rows, whatever a held move
        // kept of it.
        let places = |lane, counted: usize| match self.held_move(lane) {
            Some(held) if counted > 0 => held.count,
            _ => counted,
        };
        // Up next is read whole, so its rows are its entries. Core's count of
        // them is a read of its own, which answers before or after them.
        let manual = places(BridgeQueueLane::Manual, store.manual_queue().read(cx).len());
        let context = store.shows_playing_from(cx).then(|| ContextRows {
            entries: places(BridgeQueueLane::Context, store.upcoming_positions(cx)),
            failure: store.upcoming_failure(cx).is_some(),
        });
        QueueRows { manual_header: manual > 0, manual, context }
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
            .lane(BridgeQueueLane::Context)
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
        // reads, so the scroll stays until its write returns.
        if track_at_top && self.held_move(BridgeQueueLane::Context).is_none() {
            let anchor = self.store.read(cx).upcoming_anchor_position(cx);
            if let (Some((position, offset)), Some((start, _))) =
                (anchor, self.rows.lane(BridgeQueueLane::Context))
            {
                self.scroll_row_to(start + position, offset, cx);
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
                        || (held.dragged == entry.entry_id && held.place != place)
                })
        };
        match entry {
            Some(entry) if gone(&entry) => Shown::Nothing,
            Some(entry) => Shown::Entry(entry),
            None => Shown::Placeholder,
        }
    }

    /// Whether the list's item `index` draws nothing: a removed entry's row, or
    /// the row that a held move's entry was dragged from.
    fn draws_nothing(&self, index: usize, cx: &App) -> bool {
        match self.rows.row(index) {
            Some(QueueRow::Item { lane, place }) => {
                matches!(self.shown(lane, place, cx), Shown::Nothing)
            }
            _ => false,
        }
    }

    /// How tall the list draws an entry's row. A row is laid out and scrolled
    /// only in a table that has drawn.
    fn row_height(&self) -> Pixels {
        self.row_height.expect("a table that lays out or scrolls rows has drawn")
    }

    /// The item that shows the hover: the entry's row under the pointer, or
    /// the first one under items that draw nothing, whose place it takes.
    fn hover_row(&self, cx: &App) -> Option<usize> {
        let row = (self.hovered?..self.rows.len()).find(|index| !self.draws_nothing(*index, cx))?;
        matches!(self.rows.row(row), Some(QueueRow::Item { .. })).then_some(row)
    }

    /// Read the context's tracks around the rows on screen, or around the track
    /// that a move kept once the person scrolls it off, and keep that track or
    /// the first one on screen. While a move in what's playing from is out, the
    /// rows are the ones the drop left, so core follows that one track alone.
    fn hold(&mut self, visible: Range<usize>, cx: &mut Context<Self>) {
        self.painted = visible.clone();
        let Some(track) = self.top_track(&visible, cx) else { return };
        self.store.update(cx, |store, cx| match track {
            QueueTopTrack::OnScreen { place, rows, offset } => {
                store.show_upcoming_top_row(place, rows, offset, cx);
            }
            QueueTopTrack::OffScreen(place) => {
                store.keep_upcoming_off_screen_row(place, visible.len(), cx);
            }
        });
    }

    /// Take the row of the entry `entry_id` out at once and ask core to remove
    /// the entry.
    pub(crate) fn remove(&mut self, entry_id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.removing.insert(entry_id.clone());
        self.follow_rows(cx);
        cx.notify();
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

    /// Up next's gap `gap`, a place among its rows, as core's insert takes it:
    /// the number of entries above it. A removed entry's row draws nothing and
    /// counts as none.
    fn up_next_position(&self, gap: u32, cx: &App) -> u32 {
        let entries = (0..gap as usize)
            .filter(|place| {
                !matches!(self.shown(BridgeQueueLane::Manual, *place, cx), Shown::Nothing)
            })
            .count();
        u32::try_from(entries).expect("Up next's length is a u32")
    }

    /// The item under a pointer at `y` and the share of it that is above the
    /// pointer; `None` below the last item.
    fn row_under(&self, y: Pixels) -> Option<BridgeQueueRowUnderPointer> {
        let mut index = self.list.logical_scroll_top().item_ix;
        while let Some(bounds) = self.list.bounds_for_item(index) {
            if y < bounds.bottom() {
                return Some(BridgeQueueRowUnderPointer {
                    row: bridge_place(index),
                    share_above: f64::from((y - bounds.top()) / bounds.size.height),
                });
            }
            index += 1;
        }
        // An item that the list has not laid out since it was put in has no
        // bounds, and the drop goes above it.
        (index < self.list.item_count())
            .then(|| BridgeQueueRowUnderPointer { row: bridge_place(index), share_above: 0. })
    }

    /// What `payload` does dropped with the pointer at `y`.
    fn drop_at(&self, payload: BridgeQueuePayload, y: Pixels) -> Option<BridgeQueueDrop> {
        bridge_queue_drop(
            self.rows.layout(),
            payload,
            self.row_under(y),
            self.held_move(BridgeQueueLane::Manual).is_some(),
        )
    }

    /// The gap between the rows of `lane` around the lane's place `place`, as
    /// the table draws them, which a drop of the dragged entry there names; none
    /// when the drop moves nothing.
    fn gap_between(
        &self,
        drag: &QueueEntryDrag,
        lane: BridgeQueueLane,
        place: u32,
        cx: &App,
    ) -> Option<BridgeQueueGap> {
        let (_, count) = self.rows.lane(lane)?;
        let place = place as usize;
        let entry_id = |place| match self.shown(lane, place, cx) {
            Shown::Entry(entry) => Some(entry.entry_id),
            Shown::Placeholder | Shown::Nothing => None,
        };
        bridge_queue_move_gap(
            drag.entry.entry_id.clone(),
            place.checked_sub(1).and_then(entry_id),
            (place < count).then(|| entry_id(place)).flatten(),
        )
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
        let payload = drag.map_or(BridgeQueuePayload::Tracks, |drag| BridgeQueuePayload::Entry {
            lane: drag.lane,
        });
        let line =
            bounds.contains(&pointer).then(|| self.drop_at(payload, pointer.y)).flatten().and_then(
                |drop| match drop {
                    BridgeQueueDrop::Reorder { lane, gap, line } => drag
                        .filter(|drag| self.gap_between(drag, lane, gap, cx).is_some())
                        .map(|_| line as usize),
                    BridgeQueueDrop::Insert { line, .. } => Some(line as usize),
                },
            );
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
        let payload = BridgeQueuePayload::Entry { lane: drag.lane };
        match self.drop_at(payload, window.mouse_position().y) {
            Some(BridgeQueueDrop::Reorder { lane, gap, line }) => {
                if let Some(gap) = self.gap_between(drag, lane, gap, cx) {
                    self.reorder(drag, gap, line as usize, window, cx);
                }
            }
            Some(BridgeQueueDrop::Insert { gap, .. }) => {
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
        let y = window.mouse_position().y;
        if let Some(BridgeQueueDrop::Insert { gap, .. }) =
            self.drop_at(BridgeQueuePayload::Tracks, y)
        {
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
            QueueRow::Header(lane) => self.heading_element(&self.heading_shows(lane, cx), cx),
            QueueRow::Item { lane, place } => self.entry(index, lane, place, cx),
            QueueRow::Failure => self.failure(cx),
        };
        let theme = self.actions.theme().read(cx).theme();
        let count = self.rows.len();
        let last = index + 1 == count;
        let line = self.line.filter(|_| cx.has_active_drag());
        // The list lays out for where a motion ends, and no view reads how far
        // the motion is.
        let content = match self.row_key(index, cx) {
            Some(key) => {
                let (springs, opacity_of) = (self.motion.springs.clone(), key.clone());
                let content = Faded::new(content, move || springs.borrow().opacity(&opacity_of));
                let springs = self.motion.springs.clone();
                MovedDown::new(content, move |_, window| springs.borrow().below(&key, window))
                    .into_any_element()
            }
            None => content,
        };
        let drop_line = || div().absolute().left_0().right_0();
        // The hover is heard over the item's box, where a motion ends, so that
        // it stays as the rows move under the pointer. This box is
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

    fn placeholder_element(&self, cx: &App) -> AnyElement {
        let theme = self.actions.theme().read(cx).theme();
        let placeholder = GpuiQueuePlaceholderRow { theme }.element();
        entry_frame().child(placeholder).into_any_element()
    }

    /// What `lane`'s heading shows.
    fn heading_shows(&self, lane: BridgeQueueLane, cx: &App) -> QueueHeading {
        let store = self.store.read(cx);
        let strings = self.actions.strings().read(cx);
        let (title, count, lane) = match lane {
            BridgeQueueLane::Manual => (
                SharedString::from(text!(strings, Localizable, "Up next").into_owned()),
                store.up_next_count(cx) as usize,
                HeadingLane::UpNext,
            ),
            BridgeQueueLane::Context => (
                context_heading(
                    store.queue_context(cx).expect("the context lane has a context"),
                    strings,
                ),
                store.upcoming_total(cx),
                HeadingLane::PlayingFrom { shuffled: store.shuffled(cx) },
            ),
        };
        QueueHeading { lane, title, clears: count > 0 }
    }

    fn heading_element(&self, heading: &QueueHeading, cx: &App) -> AnyElement {
        let QueueHeading { lane: of, ref title, clears } = *heading;
        let (lane, shuffled) = match of {
            HeadingLane::UpNext => (BridgeQueueLane::Manual, None),
            HeadingLane::PlayingFrom { shuffled } => (BridgeQueueLane::Context, Some(shuffled)),
        };
        let theme = self.actions.theme().read(cx).theme();
        let strings = self.actions.strings().read(cx);
        let focus = match lane {
            BridgeQueueLane::Manual => &self.focus.clear_up_next,
            BridgeQueueLane::Context => &self.focus.clear_playing_from,
        };
        let queue = self.queue.clone();
        let clear: WindowAction = Rc::new(move |window, cx| queue.clear(lane, window, cx));
        let shuffle = shuffled.map(|on| {
            let queue = self.queue.clone();
            QueueShuffle {
                on,
                focus: &self.focus.shuffle,
                set: Rc::new(move |on, window: &mut Window, cx: &mut App| {
                    queue.set_shuffle(on, window, cx);
                }),
            }
        });
        let clear = clears.then_some(QueueClear { lane, focus, clear });
        let section = GpuiQueueSection {
            title: title.clone(),
            kind: QueueSectionKind::Lane { clear, shuffle },
            theme,
        };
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
            Shown::Placeholder => return self.placeholder_element(cx),
            Shown::Entry(entry) => entry,
        };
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
        let error = self
            .store
            .read(cx)
            .upcoming_failure(cx)
            .expect("the failure row shows while the read has failed")
            .clone();
        self.failure_element(&error, cx)
    }

    fn failure_element(&self, error: &BridgeError, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.actions.theme().read(cx).theme();
        let strings = self.actions.strings().read(cx);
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

/// What a lane's heading shows.
#[derive(Clone)]
struct QueueHeading {
    lane: HeadingLane,
    title: SharedString,
    /// Whether it offers Clear, while the lane holds tracks.
    clears: bool,
}

/// The lane that a heading is of.
#[derive(Clone, Copy)]
enum HeadingLane {
    UpNext,
    /// What's playing from, whose heading has the shuffle toggle.
    PlayingFrom {
        shuffled: bool,
    },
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
        self.row_height = Some(window.pixel_snap(PITCH));
        let table = cx.entity();
        let held = table.clone();
        let positions = VisiblePositions::new(self.rows.len(), move |visible, cx| {
            held.update(cx, |table, cx| table.hold(visible.positions, cx));
        });
        let items = list(self.list.clone(), move |index, _, cx| {
            table.update(cx, |table, cx| table.item(index, &positions, cx))
        });
        let (before, after) = (cx.weak_entity(), cx.weak_entity());
        let rows = RowsOverList {
            list: items.size_full().into_any_element(),
            before: Box::new(move |view, drawn_before, window, cx| {
                // A released table has no rows to move.
                before.update_unless_released(cx, |table, cx| {
                    table.start_motion(view, drawn_before, window, cx);
                });
            }),
            after: Box::new(move |bounds, window, cx| {
                let mut rows = Vec::new();
                after.update_unless_released(cx, |table, cx| {
                    rows = table.keep_laid_out(bounds.size.height, bounds.size.width, window, cx);
                });
                rows
            }),
        };
        let view = div()
            .id("queue-table")
            .debug_selector(|| "queue-table".into())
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
        .child(rows)
    }
}
