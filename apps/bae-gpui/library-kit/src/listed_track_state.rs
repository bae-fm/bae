//! What a view of one listed track keeps and draws: a page's row and a found track's.

use bae_gpui_album_tracks::{GpuiTrackRow, TrackRowLift, TrackRowListed};
use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiTheme, BridgeListedTrack, BridgePictureTurn, BridgeTrackList,
    BridgeTrackRow,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::AnchorBounds;
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    AnyElement, AnyView, App, Context, ElementId, Entity, FocusHandle, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, StyleRefinement, Styled, Subscription, Window,
};

use crate::{DrawnTrack, ListedTrackActions, ListedTrackRow, PointerRest, TrackListing};

/// The track of one row in a list, with what the row draws of the person's picks
/// and the track's rating. The row's view observes through it what changes the row.
pub struct ListedTrackState<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
    /// The list the row is in, which core reads the order of the picks from.
    list: BridgeTrackList,
    row: BridgeTrackRow,
    drawn: DrawnTrack,
    anchor: AnchorBounds,
    _subscriptions: [Subscription; 4],
}

impl<H, C, E, I> ListedTrackState<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    /// `state` finds this value in the row's view.
    pub fn new<V: 'static>(
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
        list: BridgeTrackList,
        row: BridgeTrackRow,
        state: fn(&mut V) -> &mut Self,
        cx: &mut Context<V>,
    ) -> Self {
        let subscriptions = [
            cx.observe(actions.ui(), move |view, _, cx| state(view).follow_picks(cx)),
            actions.observe_hearts(cx, move |view, cx| state(view).follow_rating(cx)),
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
            anchor: AnchorBounds::default(),
            _subscriptions: subscriptions,
        }
    }

    pub fn track(&self) -> &BridgeListedTrack {
        &self.row.track
    }

    /// Show what the list's next answer says of the row's track.
    pub fn show<V: 'static>(&mut self, row: &BridgeTrackRow, cx: &mut Context<V>) {
        if self.row != *row {
            self.row = row.clone();
            let track = &row.track;
            self.drawn.follow_rating(&self.actions, &track.track_id, track.rating, cx);
            cx.notify();
        }
    }

    /// The window's theme.
    pub fn theme(&self, cx: &App) -> GpuiTheme {
        self.actions.theme().read(cx).theme()
    }

    /// Open the track's album at the track.
    pub fn go_to_album(&self, cx: &mut App) {
        let track = &self.row.track;
        let (album, release) = (track.display.album_id.clone(), track.display.release_id.clone());
        self.actions.go_to_album(album, release, track.track_id.clone(), cx);
    }

    fn follow_picks<V: 'static>(&mut self, cx: &mut Context<V>) {
        if self.drawn.follow_picks(&self.actions, &self.row.track.track_id, cx) {
            cx.notify();
        }
    }

    fn follow_rating<V: 'static>(&mut self, cx: &mut Context<V>) {
        let track = &self.row.track;
        if self.drawn.follow_rating(&self.actions, &track.track_id, track.rating, cx) {
            cx.notify();
        }
    }

    /// The track's [`GpuiTrackRow`], whose element id starts with `id`, and what
    /// `prepare` takes from the row, which it may change before the row draws. `bleed` is
    /// [`TrackRowListed::bleed`].
    pub fn draw<V: 'static, T>(
        &self,
        id: &str,
        bleed: bool,
        prepare: impl FnOnce(&mut GpuiTrackRow, &Strings) -> T,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> (T, impl IntoElement) {
        let hover = Self::pointer_rest(window, cx).read(cx).fills();
        let theme = self.theme(cx);
        let saves = self.actions.track_saves();
        self.actions.strings().clone().update(cx, |strings, cx| {
            let listed =
                TrackRowListed { who: None, lift: TrackRowLift::Resting, bleed, remove: None };
            let element_id = ElementId::Name(format!("{id}-row").into());
            let mut row = GpuiTrackRow::listed(
                element_id,
                &self.row.track,
                self.row.current,
                listed,
                &saves,
                strings,
            );
            row.hover = hover;
            row.picked = self.drawn.picked;
            row.rating = self.drawn.rating;
            let prepared = prepare(&mut row, strings);
            (
                prepared,
                row.load(BridgePictureTurn::Visible, &self.images, theme, strings, window, cx),
            )
        })
    }

    /// `view` with the row's fill under the pointer, its picks, its drag and the
    /// track menu, which `focus` opens from the keyboard.
    pub fn attach<V: 'static, T>(
        &self,
        view: T,
        focus: FocusHandle,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> T
    where
        T: StatefulInteractiveElement + ParentElement + Styled,
    {
        let rest = Self::pointer_rest(window, cx);
        let view =
            view.on_hover(move |over, _, cx| rest.update(cx, |rest, cx| rest.follow(*over, cx)));
        let track = self.row.track.track_id.clone();
        let view = self.actions.attach_picks(view, track, self.list.clone(), true, window, cx);
        let listing = TrackListing { list: self.list.clone(), play: None, removal: None };
        let menu = ListedTrackRow::Listed { track: self.row.track.clone(), listing };
        self.actions.attach_menu(view, menu, focus, self.anchor.clone())
    }

    fn pointer_rest<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> Entity<PointerRest> {
        window.use_keyed_state("pointer-rest", cx, |_, _| PointerRest::default())
    }
}

/// A row's view as an item of its list, which draws it again only when its own
/// track, pick or heart changes.
pub fn listed_track_item<V: Render>(row: &Entity<V>) -> AnyElement {
    let size = StyleRefinement::default().w_full().h(GpuiTrackRow::LISTED_HEIGHT);
    AnyView::from(row.clone()).cached(size).into_any_element()
}
