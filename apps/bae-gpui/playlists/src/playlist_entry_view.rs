//! One entry of the open playlist.

use bae_gpui_album_tracks::{
    GpuiTrackRow, TrackRemoval, TrackRowLead, TrackRowLift, TrackRowListed,
};
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{BridgePictureTurn, BridgePlaylistEntryRow, BridgeTrackList};
use bae_gpui_bae_kit_services::{
    ImageCore, LibraryCalls, LibrarySessionHandle, Playback, PlaylistWrites,
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, AnchorBounds, WindowAction};
use bae_gpui_library_kit::{DrawnTrack, ListedTrackRow, TrackListing, TrackRowDragCopy};
use bae_gpui_services::{
    drag_payload::PlaylistEntryDragPayload, outputs::OutputCalls, track_save::TrackSave,
};
use gpui::{
    div, prelude::FluentBuilder, AppContext, ClickEvent, Context, ElementId, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Render, Role, SharedString,
    StatefulInteractiveElement, WeakEntity, Window,
};
use std::{cell::Cell, rc::Rc};

use crate::{playlists_playlist::GpuiPlaylistsPlaylist, GpuiPlaylistPage, PlaylistParts};

/// The drag of one entry of a playlist.
pub(crate) type EntryDrag = Rc<PlaylistEntryDragPayload>;

/// What the person can do to an entry while the page shows it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EntryEditing {
    /// The playlist is another person's, and its tracks drag out.
    Theirs,
    /// The playlist is the person's own: the row moves by dragging it and can be
    /// removed.
    Open,
    /// The person's own, while a drop's tracks are being added.
    Adding,
    /// The person's own, while a move is being written, whose order core's
    /// numbers do not match.
    Moving,
}

/// One entry's [`GpuiTrackRow`]: its number hanging left of the row, a double
/// click that plays the playlist from it, and its context menu.
pub(crate) struct PlaylistEntryView<
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
> {
    parts: PlaylistParts<H, C, E, I>,
    /// The page that shows the row.
    page: WeakEntity<GpuiPlaylistsPlaylist<H, C, E, I>>,
    playlist_id: String,
    entry: BridgePlaylistEntryRow,
    /// The entry's number, which its drag follows.
    number: Rc<Cell<u64>>,
    editing: EntryEditing,
    /// Whether the row is being dragged.
    lifted: bool,
    drawn: DrawnTrack,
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
        page: WeakEntity<GpuiPlaylistsPlaylist<H, C, E, I>>,
        playlist_id: String,
        entry: BridgePlaylistEntryRow,
        editing: EntryEditing,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&parts.ui, |row, _, cx| row.follow_picks(cx)).detach();
        parts.actions.observe_hearts(cx, |row: &mut Self, cx| row.follow_rating(cx)).detach();
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        let track = &entry.track_row.track;
        let drawn = DrawnTrack::new(&parts.actions, &track.track_id, track.rating, cx);
        let number = Rc::new(Cell::new(entry.number));
        Self {
            parts,
            page,
            playlist_id,
            entry,
            number,
            editing,
            lifted: false,
            drawn,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
        }
    }

    /// Show what the next answer says of the entry and its playlist.
    pub(crate) fn show(
        &mut self,
        entry: &BridgePlaylistEntryRow,
        editing: EntryEditing,
        cx: &mut Context<Self>,
    ) {
        if self.entry == *entry && self.editing == editing {
            return;
        }
        self.entry = entry.clone();
        self.number.set(entry.number);
        self.editing = editing;
        let track = &self.entry.track_row.track;
        self.drawn.follow_rating(&self.parts.actions, &track.track_id, track.rating, cx);
        cx.notify();
    }

    fn follow_picks(&mut self, cx: &mut Context<Self>) {
        let track = &self.entry.track_row.track.track_id;
        if self.drawn.follow_picks(&self.parts.actions, track, cx) {
            cx.notify();
        }
    }

    fn follow_rating(&mut self, cx: &mut Context<Self>) {
        let track = &self.entry.track_row.track;
        if self.drawn.follow_rating(&self.parts.actions, &track.track_id, track.rating, cx) {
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
        let saves = self.parts.actions.track_saves();
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let mut row = GpuiTrackRow::listed(
            (ElementId::from("playlist-entry"), position.clone()),
            &track,
            self.entry.track_row.current,
            TrackRowListed {
                who: None,
                lift: if self.lifted { TrackRowLift::Lifted } else { TrackRowLift::Resting },
                bleed: false,
                remove: None,
            },
            &saves,
            strings,
        );
        let number = SharedString::from(strings.ungrouped_integer(self.entry.number.into()));
        row.lead = TrackRowLead::Hanging {
            text: (self.editing != EntryEditing::Moving).then(|| number.clone()),
            width: GpuiPlaylistPage::NUMBER_WIDTH,
        };
        row.picked = self.drawn.picked;
        row.hover = *over.read(cx);
        row.rating = self.drawn.rating;
        let title = row.title.clone();
        let images = &self.parts.images;
        let drawn = self.parts.strings.update(cx, |strings, cx| {
            row.load(BridgePictureTurn::Visible, images, theme, strings, window, cx)
        });
        let play = self.play();
        let removal =
            (self.editing == EntryEditing::Open).then(|| TrackRemoval::FromPlaylist(self.remove()));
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
        // Another person's entries drag their tracks out; the person's own drag
        // to move.
        let view = self.parts.actions.attach_picks(
            view,
            track.track_id.clone(),
            list.clone(),
            self.editing == EntryEditing::Theirs,
            window,
            cx,
        );
        let view = view.when(self.editing == EntryEditing::Open, |view| {
            let drag: EntryDrag = Rc::new(self.parts.actions.entry_drag(
                self.playlist_id.clone(),
                self.entry.position_id.clone(),
                self.number.clone(),
            ));
            let (row, anchor) = (cx.entity(), self.anchor.clone());
            let (actions, images) = (self.parts.actions.clone(), self.parts.images.clone());
            let (dragged, page) = (track.clone(), self.page.clone());
            view.on_drag(drag, move |drag: &EntryDrag, grab, window, cx| {
                drag.take_hold(grab.y);
                row.update(cx, |row, cx| {
                    row.lifted = true;
                    cx.notify();
                });
                let (row, width) = (row.downgrade(), anchor.get().size.width);
                let (track, actions, images) = (dragged.clone(), actions.clone(), images.clone());
                cx.new(|cx| {
                    // The copy goes as the drag ends, dropped or not.
                    cx.on_release(move |_, cx| {
                        // A released row has nothing to set back.
                        row.update_unless_released(cx, |row, cx| {
                            row.lifted = false;
                            cx.notify();
                        });
                    })
                    .detach();
                    // The drag ends as soon as the playlist stops being the person's own, or the
                    // page goes, as when another device deletes the playlist, with no pointer
                    // move or release to say so. The copy watches the page for both, because
                    // the row it came from may have left the page.
                    match page.upgrade() {
                        Some(page) => {
                            cx.observe_in(&page, window, |_, page, window, cx| {
                                if !page.read(cx).yours() {
                                    cx.stop_active_drag(window);
                                }
                            })
                            .detach();
                            cx.observe_release_in(&page, window, |_, _, window, cx| {
                                cx.stop_active_drag(window);
                            })
                            .detach();
                        }
                        // The last drawn frame takes the pointer's events after its page
                        // goes. GPUI makes this drag the active one once this closure
                        // returns, so the drag ends after that.
                        None => cx.defer_in(window, |_, window, cx| {
                            cx.stop_active_drag(window);
                        }),
                    }
                    let hanging = (number.clone(), GpuiPlaylistPage::NUMBER_WIDTH);
                    TrackRowDragCopy::new(track, Some(hanging), width, actions, images)
                })
            })
        });
        let listing = TrackListing { list, play: Some(play), removal };
        self.parts.actions.attach_menu(
            view,
            ListedTrackRow::Listed { track, listing },
            self.focus.clone(),
            self.anchor.clone(),
        )
    }
}
