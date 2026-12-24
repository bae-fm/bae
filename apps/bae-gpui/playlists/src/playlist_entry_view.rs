//! One entry of the open playlist.

use bae_gpui_album_tracks::{
    GpuiTrackRow, TrackRemoval, TrackRowLead, TrackRowLift, TrackRowListed,
};
use bae_gpui_bae_kit::{BridgePlaylistEntryRow, BridgeTrackList, BridgeTrackRating, ImageTurn};
use bae_gpui_bae_kit_services::{
    ImageCore, LibraryCalls, LibrarySessionHandle, Playback, PlaylistWrites,
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, AnchorBounds, WindowAction};
use bae_gpui_library_kit::{ListedTrackRow, TrackListing};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, ClickEvent, Context, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Window,
};
use std::rc::Rc;

use crate::{GpuiPlaylistPage, PlaylistParts};

/// One entry's [`GpuiTrackRow`]: its number hanging left of the row, a double
/// click that plays the playlist from it, and its context menu.
pub(crate) struct PlaylistEntryView<
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
> {
    parts: PlaylistParts<H, C, E, I>,
    playlist_id: String,
    entry: BridgePlaylistEntryRow,
    /// Whether the playlist is the person's own, which lets them change it.
    yours: bool,
    /// The tracks an action on this row runs on, as the row last drew them, and
    /// whether the row is picked.
    targets: Vec<String>,
    picked: bool,
    /// The rating the row drew last.
    rating: BridgeTrackRating,
    focus: FocusHandle,
    anchor: AnchorBounds,
}

impl<H, C, E, I> PlaylistEntryView<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    pub(crate) fn new(
        parts: PlaylistParts<H, C, E, I>,
        playlist_id: String,
        entry: BridgePlaylistEntryRow,
        yours: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&parts.ui, |row, _, cx| row.follow_picks(cx)).detach();
        parts.actions.observe_hearts(cx, |row: &mut Self, cx| row.follow_rating(cx)).detach();
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        let track = &entry.track_row.track;
        let ui = parts.ui.read(cx);
        let picked = ui.picked_tracks(cx).contains(&track.track_id);
        let targets = ui.track_targets(&track.track_id, cx);
        let rating = parts.actions.shown_rating(&track.track_id, track.rating, cx);
        Self {
            parts,
            playlist_id,
            entry,
            yours,
            targets,
            picked,
            rating,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
        }
    }

    /// Show what the next answer says of the entry and its playlist.
    pub(crate) fn show(
        &mut self,
        entry: &BridgePlaylistEntryRow,
        yours: bool,
        cx: &mut Context<Self>,
    ) {
        if self.entry == *entry && self.yours == yours {
            return;
        }
        self.entry = entry.clone();
        self.yours = yours;
        let track = &self.entry.track_row.track;
        self.rating = self.parts.actions.shown_rating(&track.track_id, track.rating, cx);
        cx.notify();
    }

    fn follow_picks(&mut self, cx: &mut Context<Self>) {
        let track = &self.entry.track_row.track.track_id;
        let ui = self.parts.ui.read(cx);
        let picked = ui.picked_tracks(cx).contains(track);
        let targets = ui.track_targets(track, cx);
        if picked != self.picked || targets != self.targets {
            self.picked = picked;
            self.targets = targets;
            cx.notify();
        }
    }

    fn follow_rating(&mut self, cx: &mut Context<Self>) {
        let track = &self.entry.track_row.track;
        let rating = self.parts.actions.shown_rating(&track.track_id, track.rating, cx);
        if rating != self.rating {
            self.rating = rating;
            cx.notify();
        }
    }

    /// Play the playlist from this entry.
    fn play(&self) -> WindowAction {
        let library = self.parts.library.clone();
        let commands = self.parts.commands.clone();
        let playlist = self.playlist_id.clone();
        let position = self.entry.position_id.clone();
        Rc::new(move |window, cx| {
            let play =
                library.playback().play_playlist(playlist.clone(), Some(position.clone()), false);
            commands.play(play, window, cx);
        })
    }

    fn remove(&self) -> WindowAction {
        let library = self.parts.library.clone();
        let commands = self.parts.commands.clone();
        let playlist = self.playlist_id.clone();
        let position = self.entry.position_id.clone();
        Rc::new(move |window, cx| {
            let write = library.playlist_writes().remove_entry(playlist.clone(), position.clone());
            commands.run(write, window, cx, |(), _| {});
        })
    }
}

impl<H, C, E, I> Render for PlaylistEntryView<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let position = SharedString::from(self.entry.position_id.clone());
        let track = self.entry.track_row.track.clone();
        // Kept for as long as frames draw the row, as GPUI keeps the hover: a
        // row that a scroll takes out of view hears no leave.
        let over = window.use_keyed_state(
            (ElementId::from("playlist-entry-over"), position.clone()),
            cx,
            |_, _| false,
        );
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let mut row = GpuiTrackRow::listed(
            (ElementId::from("playlist-entry"), position.clone()),
            &track,
            self.entry.track_row.current,
            TrackRowListed { who: None, lift: TrackRowLift::Resting, bleed: false, remove: None },
            strings,
        );
        row.lead = TrackRowLead::Hanging {
            text: Some(strings.ungrouped_integer(self.entry.number.into()).into()),
            width: GpuiPlaylistPage::NUMBER_WIDTH,
        };
        row.picked = self.picked;
        row.hover = *over.read(cx);
        row.rating = self.rating;
        let title = row.title.clone();
        let images = &self.parts.images;
        let drawn = self.parts.strings.update(cx, |strings, cx| {
            row.load(ImageTurn::Visible, images, theme, strings, window, cx)
        });
        let play = self.play();
        let removal = self.yours.then(|| TrackRemoval::FromPlaylist(self.remove()));
        let list = BridgeTrackList::Playlist { playlist_id: self.playlist_id.clone() };
        let double_click = play.clone();
        let selector = format!("entry-{position}");
        let view = div()
            .id((ElementId::from("entry"), position))
            .debug_selector(|| selector)
            .track_focus(&self.focus.clone().tab_stop(true))
            .role(Role::ListItem)
            .aria_label(title)
            .on_hover(move |entered: &bool, _, cx| {
                over.update(cx, |over, cx| {
                    *over = *entered;
                    cx.notify();
                });
            })
            .on_click(move |event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    double_click(window, cx);
                }
            })
            .child(drawn);
        // Only another person's entries drag their tracks out.
        let view = self.parts.actions.attach_picks(
            view,
            track.track_id.clone(),
            list.clone(),
            !self.yours,
            window,
            cx,
        );
        let listing = TrackListing { list, play: Some(play), removal };
        self.parts.actions.attach_menu(
            view,
            ListedTrackRow::Listed { track, listing },
            self.focus.clone(),
            self.anchor.clone(),
        )
    }
}
