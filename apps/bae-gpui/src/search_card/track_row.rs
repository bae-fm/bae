//! A found track's row, a view of its own: the Mac's `SearchTrackRow`.

use std::rc::Rc;

use bae_gpui_album_tracks::{GpuiTrackRow, TrackRowLift, TrackRowListed};
use bae_gpui_bae_kit::{BridgeTrackList, BridgeTrackRow, ImageTurn};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    view_work_counter::ViewWorkCounter,
    AnchorBounds,
};
use bae_gpui_library_kit::{DrawnTrack, ListedTrackRow, PointerRest, TrackListing};
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{
    div, AnyElement, AnyView, Context, ElementId, Entity, FocusHandle, IntoElement, ParentElement,
    Render, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Subscription,
    WeakEntity, Window,
};

use super::{pressing, GpuiSearchCard, SearchCardParts, SearchPick};

/// A plain press or Return opens the track. Ctrl or Shift with a press picks it among the
/// tracks found, and its menu and drag are a track list's.
pub(super) struct SearchTrackRow<H: DesktopServices + LibraryCalls + ImageCore> {
    card: WeakEntity<GpuiSearchCard<H>>,
    parts: Rc<SearchCardParts<H>>,
    /// The search's tracks, which core reads the order of the picks from.
    list: BridgeTrackList,
    row: BridgeTrackRow,
    drawn: DrawnTrack,
    focus: FocusHandle,
    anchor: AnchorBounds,
    _subscriptions: [Subscription; 4],
}

impl<H: DesktopServices + LibraryCalls + ImageCore> SearchTrackRow<H> {
    pub(super) fn new(
        card: WeakEntity<GpuiSearchCard<H>>,
        parts: Rc<SearchCardParts<H>>,
        query: String,
        row: BridgeTrackRow,
        cx: &mut Context<Self>,
    ) -> Self {
        let actions = &parts.actions;
        let subscriptions = [
            cx.observe(actions.ui(), |view: &mut Self, _, cx| view.follow_picks(cx)),
            actions.observe_hearts(cx, |view: &mut Self, cx| view.follow_rating(cx)),
            cx.observe(actions.theme(), |_, _, cx| cx.notify()),
            cx.observe(actions.strings(), |_, _, cx| cx.notify()),
        ];
        let drawn = DrawnTrack::new(actions, &row.track.track_id, row.track.rating, cx);
        Self {
            card,
            parts,
            list: BridgeTrackList::Search { query },
            row,
            drawn,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            _subscriptions: subscriptions,
        }
    }

    /// The row as an item of the card's list, which draws it again only when its own track,
    /// pick or heart changes.
    pub(super) fn item(row: &Entity<Self>) -> AnyElement {
        let size = StyleRefinement::default().w_full().h(GpuiTrackRow::LISTED_HEIGHT);
        AnyView::from(row.clone()).cached(size).into_any_element()
    }

    /// Show what the search's next answer says of the track.
    pub(super) fn show(&mut self, row: &BridgeTrackRow, cx: &mut Context<Self>) {
        if self.row != *row {
            self.row = row.clone();
            let track = &row.track;
            self.drawn.follow_rating(&self.parts.actions, &track.track_id, track.rating, cx);
            cx.notify();
        }
    }

    fn follow_picks(&mut self, cx: &mut Context<Self>) {
        if self.drawn.follow_picks(&self.parts.actions, &self.row.track.track_id, cx) {
            cx.notify();
        }
    }

    fn follow_rating(&mut self, cx: &mut Context<Self>) {
        let track = &self.row.track;
        if self.drawn.follow_rating(&self.parts.actions, &track.track_id, track.rating, cx) {
            cx.notify();
        }
    }
}

impl<H: DesktopServices + LibraryCalls + ImageCore> Render for SearchTrackRow<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let actions = self.parts.actions.clone();
        let track_id = self.row.track.track_id.clone();
        let id = SharedString::from(format!("search-track-{track_id}"));
        let rest = window.use_keyed_state("pointer-rest", cx, |_, _| PointerRest::default());
        let hover = rest.read(cx).fills();
        let theme = actions.theme().read(cx).theme();
        let images = &self.parts.images;
        let (name, row) = actions.strings().clone().update(cx, |strings, cx| {
            let listed = TrackRowListed {
                who: None,
                lift: TrackRowLift::Resting,
                bleed: false,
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
            let name = row.spoken_name(strings);
            (name, row.load(ImageTurn::Visible, images, theme, strings, window, cx))
        });
        let control = Control::new(ElementId::Name(id), name, &self.focus);
        let view = control
            .element(div().w_full().child(row), Role::Button, theme)
            .on_hover(move |over, _, cx| rest.update(cx, |rest, cx| rest.follow(*over, cx)));
        let view =
            actions.attach_picks(view, track_id.clone(), self.list.clone(), true, window, cx);
        let listing = TrackListing { list: self.list.clone(), play: None, removal: None };
        let menu = ListedTrackRow::Listed { track: self.row.track.clone(), listing };
        let view = actions.attach_menu(view, menu, control.focus.clone(), self.anchor.clone());
        let display = &self.row.track.display;
        let (album, release) = (display.album_id.clone(), display.release_id.clone());
        let choose = pressing(self.card.clone(), move || SearchPick::Track {
            album: album.clone(),
            release: release.clone(),
            track: track_id.clone(),
        });
        control.pressed_button(
            view,
            OnReturn::PressItself,
            move |window, cx| {
                // A press with Ctrl or Shift picks, which the row's own click did.
                let modifiers = window.modifiers();
                if !modifiers.control && !modifiers.shift {
                    choose(window, cx);
                }
            },
            cx,
        )
    }
}
