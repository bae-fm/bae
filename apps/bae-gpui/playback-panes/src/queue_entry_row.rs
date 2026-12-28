//! One entry of the queue: its row, which a double click skips to, with its
//! picks and its menu, and the drag that starts from its place in the table.

use std::rc::Rc;

use bae_gpui_album_tracks::{
    GpuiTrackRow, TrackRemoval, TrackRowLift, TrackRowListed, TrackRowRemove,
};
use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgePictureTurn, BridgeQueueEntry, BridgeQueueLane, BridgeTrackList,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_library_kit::{
    DrawnTrack, ListedTrackActions, ListedTrackRow, QueueActions, TrackListing, TrackRowDragCopy,
};
use bae_gpui_services::{
    drag_payload::QueueEntryDragPayload, outputs::OutputCalls, track_save::TrackSave,
};
use gpui::{
    div, AnyElement, AppContext, ClickEvent, Context, Div, ElementId, InteractiveElement,
    IntoElement, ListState, ParentElement, Render, Role, Stateful, StatefulInteractiveElement,
    Styled, WeakEntity, Window,
};

use crate::{
    queue_table::{RowHandles, PITCH},
    GpuiQueueTable,
};

/// The drag of a queue entry.
pub(crate) type QueueEntryDrag = Rc<QueueEntryDragPayload>;

/// The box an entry's row, or its placeholder, has in the table.
pub(crate) fn entry_frame() -> Div {
    div().w_full().h(PITCH).px(ThemeSpace::RELATED).pb(ThemeSpace::HAIRLINE)
}

/// Makes `place`, the box of an entry's row in the table, the source of `drag`,
/// under whose pointer a copy of the row goes, as wide as the rows of `list`.
/// The table attaches this to the row's place, so that a row does not render
/// when whether it may be dragged changes.
pub(crate) fn drag_source<H, C, E, I>(
    place: Stateful<Div>,
    drag: QueueEntryDragPayload,
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
    list: ListState,
) -> Stateful<Div>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    place.on_drag(Rc::new(drag), move |drag: &QueueEntryDrag, _, _, cx| {
        // Read as the drag starts: the list is not to be read while it lays out
        // its items.
        let width = list.viewport_bounds().size.width - ThemeSpace::RELATED * 2.;
        let track = drag.entry.track.clone();
        let (actions, images) = (actions.clone(), images.clone());
        cx.new(|_| TrackRowDragCopy::new(track, None, width, actions, images))
    })
}

/// One entry's [`GpuiTrackRow`]. It renders when what it shows changes, and the
/// table renders without it otherwise.
pub(crate) struct QueueEntryRow<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore>
{
    actions: ListedTrackActions<H, C, E>,
    queue: Rc<QueueActions<H>>,
    images: ImageStore<I>,
    /// Weak, since the table keeps its rows' views.
    table: WeakEntity<GpuiQueueTable<H, C, E, I>>,
    entry: BridgeQueueEntry,
    lane: BridgeQueueLane,
    handles: RowHandles,
    drawn: DrawnTrack,
    hover: bool,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    QueueEntryRow<H, C, E, I>
{
    pub(crate) fn new(
        actions: ListedTrackActions<H, C, E>,
        queue: Rc<QueueActions<H>>,
        images: ImageStore<I>,
        table: WeakEntity<GpuiQueueTable<H, C, E, I>>,
        entry: BridgeQueueEntry,
        lane: BridgeQueueLane,
        handles: RowHandles,
        hover: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(actions.ui(), |row, _, cx| row.follow_picks(cx)).detach();
        actions.observe_hearts(cx, |row: &mut Self, cx| row.follow_rating(cx)).detach();
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        let drawn = DrawnTrack::new(&actions, &entry.track.track_id, entry.track.rating, cx);
        Self { actions, queue, images, table, entry, lane, handles, drawn, hover }
    }

    /// Show what the table has of the entry now. The table calls this outside a
    /// draw, since a change during a draw draws nothing again.
    pub(crate) fn show(
        &mut self,
        entry: &BridgeQueueEntry,
        lane: BridgeQueueLane,
        hover: bool,
        cx: &mut Context<Self>,
    ) {
        if self.entry == *entry && self.lane == lane && self.hover == hover {
            return;
        }
        if self.entry != *entry {
            let track = &entry.track;
            self.drawn = DrawnTrack::new(&self.actions, &track.track_id, track.rating, cx);
            self.entry = entry.clone();
        }
        self.lane = lane;
        self.hover = hover;
        cx.notify();
    }

    /// The row's [`GpuiTrackRow`], whose Remove from queue button calls
    /// `remove`.
    fn track_row(
        &self,
        remove: WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.actions.theme().read(cx).theme();
        let BridgeQueueEntry { entry_id, track } = &self.entry;
        let listed = TrackRowListed {
            who: None,
            lift: TrackRowLift::Resting,
            bleed: false,
            remove: Some(TrackRowRemove { focus: self.handles.remove.clone(), perform: remove }),
        };
        let saves = self.actions.track_saves();
        self.actions.strings().clone().update(cx, |strings, cx| {
            let id = ElementId::Name(format!("queue-entry-{entry_id}").into());
            let mut row = GpuiTrackRow::listed(id, track, None, listed, &saves, strings);
            row.hover = self.hover;
            row.picked = self.drawn.picked;
            row.rating = self.drawn.rating;
            row.load(BridgePictureTurn::Visible, &self.images, theme, strings, window, cx)
        })
    }

    /// The row as it looks, for the table to draw over its list, which gives it
    /// no input.
    pub(crate) fn picture(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let row = self.track_row(Rc::new(|_, _| {}), window, cx);
        entry_frame().child(row).into_any_element()
    }

    /// Show a pick or an unpick of the row's track. The targets of an action on
    /// the row show nowhere in it.
    fn follow_picks(&mut self, cx: &mut Context<Self>) {
        let picked = self.drawn.picked;
        self.drawn.follow_picks(&self.actions, &self.entry.track.track_id, cx);
        if self.drawn.picked != picked {
            cx.notify();
        }
    }

    fn follow_rating(&mut self, cx: &mut Context<Self>) {
        let track = &self.entry.track;
        if self.drawn.follow_rating(&self.actions, &track.track_id, track.rating, cx) {
            cx.notify();
        }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for QueueEntryRow<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let BridgeQueueEntry { entry_id, track } = self.entry.clone();
        // The row's listeners and its open menu keep the table, and the row
        // itself does not.
        let table = self.table.upgrade().expect("a row renders inside its table");
        let remove: WindowAction = {
            let entry_id = entry_id.clone();
            Rc::new(move |window, cx| {
                table.update(cx, |table, cx| table.remove(entry_id.clone(), window, cx));
            })
        };
        let skip: WindowAction = {
            let (queue, entry_id) = (self.queue.clone(), entry_id.clone());
            Rc::new(move |window, cx| queue.skip_to(entry_id.clone(), window, cx))
        };
        let row = self.track_row(remove.clone(), window, cx);
        let play = skip.clone();
        let view = entry_frame()
            .id(ElementId::Name(format!("queue-row-{entry_id}").into()))
            .role(Role::ListItem)
            .aria_label(track.display.title.clone())
            .on_click(move |event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    play(window, cx);
                }
            });
        let list = match self.lane {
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
        let menu = ListedTrackRow::Listed {
            track,
            listing: TrackListing {
                list,
                play: Some(skip),
                removal: Some(TrackRemoval::FromQueue(remove)),
            },
        };
        self.actions
            .attach_menu(view, menu, self.handles.menu.clone(), self.handles.anchor.clone())
            .child(row)
    }
}
