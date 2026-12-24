//! A track in a page's list, where no click plays: a work's recording. The Mac's
//! `PageTrackRow`.

use bae_gpui_album_tracks::{GpuiTrackRow, TrackRowLift, TrackRowListed};
use bae_gpui_bae_kit::{BridgeTrackList, BridgeTrackRow, ImageTurn};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, AnchorBounds};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, AnyElement, AnyView, ClickEvent, Context, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Render, Role, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Subscription, Window,
};

use crate::{DrawnTrack, ListedTrackActions, ListedTrackRow, PointerRest, TrackListing};

/// A [`GpuiTrackRow`] of a page's list, which fills under the pointer. A double
/// click opens the track's album at the track, and the person picks tracks
/// together, drags them out and opens the track menu on it.
pub struct PageTrackRow<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
    /// The list the row is in, which core reads the order of the page's tracks
    /// from.
    list: BridgeTrackList,
    row: BridgeTrackRow,
    drawn: DrawnTrack,
    focus: FocusHandle,
    anchor: AnchorBounds,
    _subscriptions: [Subscription; 4],
}

impl<H, C, E, I> PageTrackRow<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    pub fn new(
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
        list: BridgeTrackList,
        row: BridgeTrackRow,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(actions.ui(), |view: &mut Self, _, cx| view.follow_picks(cx)),
            actions.observe_hearts(cx, |view: &mut Self, cx| view.follow_rating(cx)),
            cx.observe(actions.theme(), |_, _, cx| cx.notify()),
            cx.observe(actions.strings(), |_, _, cx| cx.notify()),
        ];
        let track = &row.track;
        let drawn = DrawnTrack::new(&actions, &track.track_id, track.rating, cx);
        Self {
            actions,
            images,
            list,
            row,
            drawn,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            _subscriptions: subscriptions,
        }
    }

    /// The row as an item of its page's list, which draws it again only when
    /// its own track, pick or heart changes.
    pub fn item(row: &Entity<Self>) -> AnyElement {
        let size = StyleRefinement::default().w_full().h(GpuiTrackRow::LISTED_HEIGHT);
        AnyView::from(row.clone()).cached(size).into_any_element()
    }

    pub fn track_id(&self) -> &str {
        &self.row.track.track_id
    }

    /// Show what the list's next answer says of the row's track.
    pub fn show(&mut self, row: &BridgeTrackRow, cx: &mut Context<Self>) {
        if self.row != *row {
            self.row = row.clone();
            let track = &row.track;
            self.drawn.follow_rating(&self.actions, &track.track_id, track.rating, cx);
            cx.notify();
        }
    }

    fn follow_picks(&mut self, cx: &mut Context<Self>) {
        if self.drawn.follow_picks(&self.actions, &self.row.track.track_id, cx) {
            cx.notify();
        }
    }

    fn follow_rating(&mut self, cx: &mut Context<Self>) {
        let track = &self.row.track;
        if self.drawn.follow_rating(&self.actions, &track.track_id, track.rating, cx) {
            cx.notify();
        }
    }

    fn click(&mut self, event: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.click_count() == 2 {
            let track = &self.row.track;
            let (album, release) =
                (track.display.album_id.clone(), track.display.release_id.clone());
            self.actions.go_to_album(album, release, track.track_id.clone(), cx);
        }
    }
}

impl<H, C, E, I> Render for PageTrackRow<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.actions.theme().read(cx).theme();
        let track_id = self.row.track.track_id.clone();
        let id = SharedString::from(format!("page-track-{track_id}"));
        let rest = window.use_keyed_state("pointer-rest", cx, |_, _| PointerRest::default());
        let hover = rest.read(cx).fills();
        let images = self.images.clone();
        let row = self.actions.strings().clone().update(cx, |strings, cx| {
            let listed = TrackRowListed {
                who: None,
                lift: TrackRowLift::Resting,
                bleed: true,
                remove: None,
            };
            let element_id = ElementId::Name(format!("{id}-row").into());
            let mut row = GpuiTrackRow::listed(
                element_id,
                &self.row.track,
                self.row.current,
                listed,
                strings,
            );
            row.hover = hover;
            row.picked = self.drawn.picked;
            row.rating = self.drawn.rating;
            row.load(ImageTurn::Visible, &images, theme, strings, window, cx)
        });
        let debug = id.clone();
        // A screen reader's focus and the row's picked state are the item's.
        let view = div()
            .id(id)
            .debug_selector(move || debug.into())
            .role(Role::ListItem)
            .aria_label(self.row.track.display.title.clone())
            .w_full()
            .on_hover(move |over, _, cx| rest.update(cx, |rest, cx| rest.follow(*over, cx)))
            .on_click(cx.listener(Self::click));
        let view = self.actions.attach_picks(view, track_id, self.list.clone(), true, window, cx);
        let listing = TrackListing { list: self.list.clone(), play: None, removal: None };
        let menu = ListedTrackRow::Listed { track: self.row.track.clone(), listing };
        self.actions.attach_menu(view, menu, self.focus.clone(), self.anchor.clone()).child(row)
    }
}
