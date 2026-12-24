//! The table of the queue's two lanes, over one variable list: the Mac's
//! `QueueTable` and `QueueTableController`.

use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

use bae_gpui_album_grid::AlbumDrag;
use bae_gpui_album_tracks::{
    GpuiTrackRow, TrackRemoval, TrackRowLift, TrackRowListed, TrackRowRemove,
};
use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeListedTrack, BridgePlaybackContext, BridgePlaybackSourceKind, BridgeQueueEntry,
    BridgeQueueLane, BridgeTrackList, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, PlaybackStore,
};
use bae_gpui_bae_kit_views::{
    next_frame::on_next_frame, view_work_counter::ViewWorkCounter, AnchorBounds, GpuiNotice,
    NoticeAction, NoticeDetails, NoticeHeading, NoticeLook, VisiblePositions, WindowAction,
};
use bae_gpui_components::GpuiQueueInsertLine;
use bae_gpui_library_kit::{
    clear_picks_while_shown, Dropped, ListedTrackActions, ListedTrackRow, QueueActions, TrackDrag,
    TrackListing,
};
use bae_gpui_services::{
    drag_payload::QueueEntryDragPayload, outputs::OutputCalls, track_save::TrackSave,
};
use gpui::{
    div, list, prelude::FluentBuilder, px, AnyElement, App, AppContext, Bounds, ClickEvent,
    Context, DragMoveEvent, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ListAlignment, ListOffset, ListState, ParentElement, Pixels, Point, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{
    queue_table_layout::{
        ContextRows, LaneItem, LaneItems, QueueDrop, QueuePayload, QueueRow, QueueRows,
    },
    GpuiQueuePlaceholderRow, GpuiQueueSection, QueueClear, QueueSectionKind, QueueShuffle,
};

/// The drag of a queue entry.
type QueueEntryDrag = Rc<QueueEntryDragPayload>;

/// How tall an entry's row is, with the gap under it.
const PITCH: Pixels = px(53.);
/// How long the rows under a removed row take to move up.
const MOTION: Duration = Duration::from_millis(200);

/// A reorder whose write has not returned, which the rows show as made.
struct Held {
    lane: BridgeQueueLane,
    /// The lane's gap that the entry was dropped in.
    gap: usize,
    entry: BridgeQueueEntry,
}

/// The space that a removed row still takes above the table's item `index`,
/// which closes over [`MOTION`].
#[derive(Clone)]
struct Leaving {
    index: usize,
    entry_id: String,
    began: Instant,
}

/// What a mounted entry's row keeps from one frame to the next.
#[derive(Clone)]
struct RowHandles {
    menu: FocusHandle,
    remove: FocusHandle,
    anchor: AnchorBounds,
    /// The entry's index among its lane's entries as last drawn.
    source: Rc<Cell<usize>>,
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
    /// Reorders whose writes have not returned, which the rows show as made.
    held: Vec<Held>,
    /// The removed entries whose writes have not returned, whose rows draw
    /// nothing.
    removing: BTreeSet<String>,
    leaving: Option<Leaving>,
    /// The space that `leaving` takes in this frame.
    space: Option<(usize, Pixels)>,
    /// The item under the pointer, whose row keeps the hover as another entry
    /// takes its place.
    hovered: Option<usize>,
    /// The item that showed the hover as last drawn.
    hover_drawn: Option<usize>,
    /// The item that the drop line is drawn above; the list's length draws it
    /// under the last item.
    line: Option<usize>,
    /// Whether a context plays and whether it is shuffled, which the upcoming
    /// list was last opened for.
    opened: (bool, bool),
    picked: BTreeSet<String>,
    handles: HashMap<String, RowHandles>,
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
            cx.notify();
        })
        .detach();
        let manual = store.read(cx).manual_queue().clone();
        cx.observe(&manual, |table, _, cx| {
            table.sync(cx);
            cx.notify();
        })
        .detach();
        let status = store.read(cx).queue_status().clone();
        cx.observe(&status, |table, _, cx| {
            table.open_upcoming(cx);
            table.sync(cx);
            cx.notify();
        })
        .detach();
        cx.observe(actions.ui(), |table, ui, cx| {
            let picked = ui.read(cx).picked_tracks(cx).clone();
            if table.picked != picked {
                table.picked = picked;
                cx.notify();
            }
        })
        .detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        actions.observe_hearts(cx, |_: &mut Self, cx| cx.notify()).detach();
        clear_picks_while_shown(actions.ui(), cx);
        let closed = store.clone();
        cx.on_release(move |_, cx| drop(closed.update(cx, |store, cx| store.close_upcoming(cx))))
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
            picked: actions.ui().read(cx).picked_tracks(cx).clone(),
            actions,
            queue,
            images,
            list: ListState::new(0, ListAlignment::Top, PITCH),
            rows: QueueRows::default(),
            held: Vec::new(),
            removing: BTreeSet::new(),
            leaving: None,
            space: None,
            hovered: None,
            hover_drawn: None,
            line: None,
            opened: (false, false),
            handles: HashMap::new(),
            focus,
        };
        table.open_upcoming(cx);
        table.sync(cx);
        table
    }

    /// Open the context's list when a context appears or shuffle changes.
    fn open_upcoming(&mut self, cx: &mut Context<Self>) {
        let store = self.store.read(cx);
        let wanted = (store.queue_context(cx).is_some(), store.shuffled(cx));
        if wanted != self.opened {
            self.opened = wanted;
            if wanted.0 {
                self.queue.show_upcoming(&self.store, cx);
            }
        }
    }

    fn rows_now(&self, cx: &App) -> QueueRows {
        let store = self.store.read(cx);
        let items = |lane, count| {
            let held = self.held.iter().find(|held| held.lane == lane);
            LaneItems::new(count, held.map(|held| held.gap))
        };
        let manual_count = store.up_next_count(cx) as usize;
        let total = store.upcoming_total(cx);
        let failure = store.upcoming_failure(cx).is_some();
        let context = (store.queue_context(cx).is_some() && (total > 0 || failure))
            .then(|| ContextRows { entries: items(BridgeQueueLane::Context, total), failure });
        QueueRows {
            manual_header: manual_count > 0,
            manual: items(BridgeQueueLane::Manual, manual_count),
            context,
        }
    }

    /// Bring the list's items to the lanes. Each part of the table grows and
    /// shrinks at its own end, so the list keeps its scroll position.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let rows = self.rows_now(cx);
        let top = self.list.logical_scroll_top();
        let mut start = 0;
        for (old, new) in self.rows.parts().into_iter().zip(rows.parts()) {
            if new > old {
                self.list.splice(start + old..start + old, new - old);
            } else if new < old {
                self.list.splice(start + new..start + old, 0);
            }
            start += new;
        }
        // The list moves a top item down with rows inserted at it, and a table
        // at its top stays there.
        if top.item_ix == 0 && top.offset_in_item == px(0.) {
            self.list.scroll_to(ListOffset::default());
        }
        self.rows = rows;
    }

    fn entry_at(&self, lane: BridgeQueueLane, source: usize, cx: &App) -> Option<BridgeQueueEntry> {
        let store = self.store.read(cx);
        match lane {
            BridgeQueueLane::Manual => store.manual_queue().read(cx).get(source),
            BridgeQueueLane::Context => store.upcoming_item(source, cx),
        }
        .cloned()
    }

    /// What the lane's item `item` shows: an entry, a placeholder while the
    /// entry has not arrived, or nothing, for a removed entry and for a moved
    /// entry where the lane's rows have it.
    fn shown(&self, lane: BridgeQueueLane, item: LaneItem, cx: &App) -> Shown {
        let held = self.held.iter().find(|held| held.lane == lane);
        let entry = match item {
            LaneItem::Moved => Some(held.expect("a moved item has its held reorder").entry.clone()),
            LaneItem::Entry(source) => {
                let entry = self.entry_at(lane, source, cx);
                let moved = |entry: &BridgeQueueEntry| {
                    held.is_some_and(|held| held.entry.entry_id == entry.entry_id)
                };
                if entry.as_ref().is_some_and(moved) {
                    return Shown::Nothing;
                }
                entry
            }
        };
        match entry {
            Some(entry) if self.removing.contains(&entry.entry_id) => Shown::Nothing,
            Some(entry) => Shown::Entry(entry),
            None => Shown::Placeholder,
        }
    }

    /// The item that shows the hover: the entry's row under the pointer, or
    /// the first one under items that draw nothing, whose place it takes.
    fn hover_row(&self, cx: &App) -> Option<usize> {
        let nothing = |index: &usize| match self.rows.row(*index) {
            Some(QueueRow::Item { lane, item }) => {
                matches!(self.shown(lane, item, cx), Shown::Nothing)
            }
            _ => false,
        };
        let row = (self.hovered?..self.rows.len()).find(|index| !nothing(index))?;
        matches!(self.rows.row(row), Some(QueueRow::Item { .. })).then_some(row)
    }

    /// Read the context's tracks around the rows on screen.
    fn hold(&mut self, visible: Range<usize>, cx: &mut Context<Self>) {
        let (Some((start, count)), Some(context)) = (self.rows.layout().context, self.rows.context)
        else {
            return;
        };
        let (first, end) = (visible.start.max(start), visible.end.min(start + count));
        let mut sources =
            (first..end).filter_map(|index| match context.entries.item(index - start) {
                LaneItem::Entry(source) => Some(source),
                LaneItem::Moved => None,
            });
        let Some(one) = sources.next() else { return };
        let other = sources.next_back().unwrap_or(one);
        self.store.update(cx, |store, cx| store.hold_upcoming(one..other + 1, cx));
    }

    /// Take the entry's row at `index` out at once and ask core to remove its
    /// entry.
    fn remove(
        &mut self,
        index: usize,
        entry_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.removing.insert(entry_id.clone());
        cx.notify();
        if !cx.reduce_motion() {
            let began = cx.background_executor().now();
            self.leaving = Some(Leaving { index, entry_id: entry_id.clone(), began });
        }
        let table = cx.entity();
        let returned = entry_id.clone();
        self.queue.remove_entry(entry_id, window, cx, move |cx| {
            // The rows show what is stored again, so an entry whose removal
            // failed comes back.
            table.update(cx, |table, cx| {
                table.removing.remove(&returned);
                cx.notify();
            });
        });
    }

    /// Show the reorder `held` as made and ask core to move its entry to index
    /// `to` of its lane.
    fn reorder(&mut self, held: Held, to: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (lane, entry_id) = (held.lane, held.entry.entry_id.clone());
        self.held.push(held);
        self.sync(cx);
        cx.notify();
        let table = cx.entity();
        self.queue.reorder_entry(entry_id, lane, to as u64, window, cx, move |cx| {
            table.update(cx, |table, cx| {
                table.held.retain(|held| held.lane != lane);
                table.sync(cx);
                cx.notify();
            });
        });
    }

    /// Whether a row of `lane` may start a drag: while a reorder of the lane or
    /// any removal is out, the rows' places are not core's.
    fn can_drag(&self, lane: BridgeQueueLane) -> bool {
        self.removing.is_empty() && self.held.iter().all(|held| held.lane != lane)
    }

    /// Up next's gap `gap`, a place among its items, as core's insert takes it:
    /// the number of entries above it. A removed entry's item draws nothing and
    /// counts as none, and so does a moved entry's item where the lane's rows
    /// still have it.
    fn up_next_position(&self, gap: usize, cx: &App) -> u32 {
        let entries = (0..gap)
            .filter(|at| {
                let item = self.rows.manual.item(*at);
                !matches!(self.shown(BridgeQueueLane::Manual, item, cx), Shown::Nothing)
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

    fn drag_over(
        &mut self,
        payload: QueuePayload,
        pointer: Point<Pixels>,
        bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let line = bounds
            .contains(&pointer)
            .then(|| self.rows.layout().drop(payload, self.gap_at(pointer.y)))
            .flatten()
            .and_then(|(drop, line)| (drop != QueueDrop::Stay).then_some(line));
        if self.line != line {
            self.line = line;
            cx.notify();
        }
    }

    fn drop_entry(&mut self, drag: &QueueEntryDrag, window: &mut Window, cx: &mut Context<Self>) {
        self.line = None;
        cx.notify();
        if !self.queue.takes(drag) {
            return;
        }
        let payload = QueuePayload::Entry { lane: drag.lane, from: drag.from.get() };
        let gap = self.gap_at(window.mouse_position().y);
        match self.rows.layout().drop(payload, gap) {
            Some((QueueDrop::Reorder { lane, to, gap }, _)) => {
                let held = Held { lane, gap, entry: drag.entry.clone() };
                self.reorder(held, to, window, cx);
            }
            Some((QueueDrop::Insert { gap }, _)) => {
                let tracks = vec![drag.entry.track.track_id.clone()];
                self.queue.insert_tracks(tracks, self.up_next_position(gap, cx), window, cx);
            }
            Some((QueueDrop::Stay, _)) | None => {}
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
        if let Some((QueueDrop::Insert { gap }, _)) =
            self.rows.layout().drop(QueuePayload::Tracks, gap)
        {
            self.queue.insert_dropped(&dropped, self.up_next_position(gap, cx), window, cx);
        }
    }

    fn hover(&mut self, index: usize, over: bool, cx: &mut Context<Self>) {
        self.hovered =
            if over { Some(index) } else { self.hovered.filter(|hovered| *hovered != index) };
        // Each item says for itself whether the pointer is on it, so the table
        // draws again only if, once they all have, the hover shows elsewhere.
        let table = cx.entity();
        cx.defer(move |cx| {
            table.update(cx, |table, cx| {
                if table.hover_row(cx) != table.hover_drawn {
                    cx.notify();
                }
            });
        });
    }

    /// Take the space the removed row still takes in this frame, and ask for
    /// the next one while it closes.
    fn step_motion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        self.leaving = self.leaving.take().filter(|leaving| now - leaving.began < MOTION);
        self.space = self.leaving.as_ref().map(|leaving| {
            let phase = (now - leaving.began).as_secs_f32() / MOTION.as_secs_f32();
            (leaving.index, PITCH * (1. - gpui::ease_out_quint()(phase)))
        });
        if self.space.is_some() {
            let table = cx.entity_id();
            on_next_frame(window, cx, "Move the rows under a removed row", move |_, cx| {
                cx.notify(table);
            });
        }
    }

    fn item(
        &mut self,
        index: usize,
        positions: &VisiblePositions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let row = self.rows.row(index).expect("the list has one item for each of the rows");
        let content = match row {
            QueueRow::Header(lane) => self.heading(lane, cx),
            QueueRow::Item { lane, item } => self.entry(index, lane, item, window, cx),
            QueueRow::Failure => self.failure(cx),
        };
        let theme = self.actions.theme().read(cx).theme();
        let count = self.rows.len();
        let last = index + 1 == count;
        let line = self.line.filter(|_| cx.has_active_drag());
        let space = self.space.filter(|(at, _)| *at == index).map(|(_, space)| space);
        let drop_line = || div().absolute().left_0().right_0();
        div()
            // The item, with the space a removed row still takes above it, so
            // that the hover stays as the rows move up under the pointer.
            .id(("queue-item", index))
            .on_hover(cx.listener(move |table, over: &bool, _, cx| table.hover(index, *over, cx)))
            .relative()
            .w_full()
            .when_some(space, Styled::pt)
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
        item: LaneItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown = self.shown(lane, item, cx);
        let theme = self.actions.theme().read(cx).theme();
        let frame = div().h(PITCH).px(ThemeSpace::RELATED).pb(ThemeSpace::HAIRLINE);
        let entry = match shown {
            Shown::Nothing => return div().into_any_element(),
            Shown::Placeholder => {
                let strings = self.actions.strings().read(cx);
                let placeholder = GpuiQueuePlaceholderRow { theme }.element(strings);
                return frame.child(placeholder).into_any_element();
            }
            Shown::Entry(entry) => entry,
        };
        let BridgeQueueEntry { entry_id, track } = entry.clone();
        // A removed entry that shows again is back in its lane, with no space
        // left to close above it.
        if self.leaving.as_ref().is_some_and(|leaving| leaving.entry_id == entry_id) {
            (self.leaving, self.space) = (None, None);
        }
        let handles = self
            .handles
            .entry(entry_id.clone())
            .or_insert_with(|| RowHandles {
                menu: cx.focus_handle().tab_stop(true),
                remove: cx.focus_handle(),
                anchor: AnchorBounds::default(),
                source: Rc::default(),
            })
            .clone();
        if let LaneItem::Entry(source) = item {
            handles.source.set(source);
        }
        let hover = self.hover_drawn == Some(index);
        let remove: WindowAction = {
            let (table, entry_id) = (cx.entity(), entry_id.clone());
            Rc::new(move |window, cx| {
                table.update(cx, |table, cx| table.remove(index, entry_id.clone(), window, cx));
            })
        };
        let skip: WindowAction = {
            let (queue, entry_id) = (self.queue.clone(), entry_id.clone());
            Rc::new(move |window, cx| queue.skip_to(entry_id.clone(), window, cx))
        };
        let listed = TrackRowListed {
            who: None,
            lift: TrackRowLift::Resting,
            bleed: false,
            remove: Some(TrackRowRemove { focus: handles.remove, perform: remove.clone() }),
        };
        let picked = self.picked.contains(&track.track_id);
        let rating = self.actions.shown_rating(&track.track_id, track.rating, cx);
        let row = self.actions.strings().clone().update(cx, |strings, cx| {
            let id = ElementId::Name(format!("queue-entry-{entry_id}").into());
            let mut row = GpuiTrackRow::listed(id, &track, None, listed, strings);
            row.hover = hover;
            row.picked = picked;
            row.rating = rating;
            row.load(ImageTurn::Visible, &self.images, theme, strings, window, cx)
        });
        let play = skip.clone();
        let view = frame
            .id(("queue-row", index))
            .debug_selector(move || format!("queue-row-{index}"))
            .role(Role::ListItem)
            .aria_label(track.display.title.clone())
            .on_click(move |event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    play(window, cx);
                }
            });
        let list = match lane {
            BridgeQueueLane::Manual => BridgeTrackList::UpNext,
            BridgeQueueLane::Context => BridgeTrackList::Upcoming,
        };
        let view = self.actions.attach_picks(
            view,
            track.track_id.clone(),
            list.clone(),
            false,
            window,
            cx,
        );
        let view = view.when(self.can_drag(lane), |view| {
            let drag = Rc::new(self.queue.entry_drag(lane, entry, handles.source.clone()));
            let list = self.list.clone();
            let (actions, images) = (self.actions.clone(), self.images.clone());
            view.on_drag(drag, move |drag: &QueueEntryDrag, _, _, cx| {
                // Read as the drag starts: the list is not to be read while it
                // lays out its items.
                let width = list.viewport_bounds().size.width - ThemeSpace::RELATED * 2.;
                let track = drag.entry.track.clone();
                let (actions, images) = (actions.clone(), images.clone());
                cx.new(|_| DragPreview { track, width, actions, images })
            })
        });
        let menu = ListedTrackRow::Listed {
            track,
            listing: TrackListing {
                list,
                play: Some(skip),
                removal: Some(TrackRemoval::FromQueue(remove)),
            },
        };
        self.actions
            .attach_menu(view, menu, handles.menu, handles.anchor)
            .child(row)
            .into_any_element()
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
    /// An entry that is removed, or that shows where it was moved to.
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

/// What follows the pointer while an entry is dragged: a copy of its row.
struct DragPreview<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    track: BridgeListedTrack,
    width: Pixels,
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for DragPreview<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme: GpuiTheme = self.actions.theme().read(cx).theme();
        let listed =
            TrackRowListed { who: None, lift: TrackRowLift::Dragging, bleed: false, remove: None };
        let row = self.actions.strings().clone().update(cx, |strings, cx| {
            let row = GpuiTrackRow::listed("queue-drag", &self.track, None, listed, strings);
            row.load(ImageTurn::Visible, &self.images, theme, strings, window, cx)
        });
        div().w(self.width).child(row)
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for GpuiQueueTable<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.step_motion(window, cx);
        self.hover_drawn = self.hover_row(cx);
        let table = cx.entity();
        let held = table.clone();
        let positions = VisiblePositions::new(self.rows.len(), move |visible, cx| {
            held.update(cx, |table, cx| table.hold(visible.positions, cx));
        });
        let items = list(self.list.clone(), move |index, window, cx| {
            table.update(cx, |table, cx| table.item(index, &positions, window, cx))
        });
        div()
            .id("queue-table")
            .size_full()
            .role(Role::List)
            .on_drag_move(cx.listener(|table, event: &DragMoveEvent<QueueEntryDrag>, _, cx| {
                let drag = event.drag(cx);
                let payload = QueuePayload::Entry { lane: drag.lane, from: drag.from.get() };
                table.drag_over(payload, event.event.position, event.bounds, cx);
            }))
            .on_drag_move(cx.listener(|table, event: &DragMoveEvent<TrackDrag>, _, cx| {
                table.drag_over(QueuePayload::Tracks, event.event.position, event.bounds, cx);
            }))
            .on_drag_move(cx.listener(|table, event: &DragMoveEvent<AlbumDrag>, _, cx| {
                table.drag_over(QueuePayload::Tracks, event.event.position, event.bounds, cx);
            }))
            .on_drop(cx.listener(|table, drag: &QueueEntryDrag, window, cx| {
                table.drop_entry(drag, window, cx);
            }))
            .on_drop(cx.listener(|table, drag: &TrackDrag, window, cx| {
                table.drop_from_elsewhere(Dropped::Tracks(drag.clone()), window, cx);
            }))
            .on_drop(cx.listener(|table, drag: &AlbumDrag, window, cx| {
                table.drop_from_elsewhere(Dropped::Albums(drag.clone()), window, cx);
            }))
            .child(items.size_full())
    }
}
