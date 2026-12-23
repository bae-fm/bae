//! The open playlist's page in the side pane: the Mac's `MacPlaylistPage`.

use std::{collections::HashMap, rc::Rc};

use bae_gpui_album_tracks::{
    GpuiTrackRow, TrackRemoval, TrackRowLead, TrackRowLift, TrackRowListed,
};
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, FactList},
    text,
    text_direction::TextDirection,
    theme::{ThemeRadius, ThemeSpace},
    BridgePlaylistEntryRow, BridgePlaylistHead, BridgeTrackList, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageCore, LibraryCalls, LibrarySessionHandle, Playback, PlaylistWrites,
};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, AnchorBounds, WindowAction,
};
use bae_gpui_components::{GpuiMoreMenu, GpuiPersonTag, MoreMenuLook, PlaylistPicture};
use bae_gpui_library_kit::{
    clear_picks_while_shown, delete_playlist_confirmation, ListedTrackRow, TrackListing,
};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave, ui_store::SheetRequest};
use gpui::{
    div, px, AnyElement, ClickEvent, Context, ElementId, FocusHandle, InteractiveElement,
    IntoElement, ListAlignment, ListState, ParentElement, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{
    list_items::splice_items,
    playlists_menu::{GpuiPlaylistsMenu, PlaylistOwnerActions},
    read_failure::read_failure,
    GpuiPlaylistHeader, GpuiPlaylistPage, PlaylistParts,
};

/// How far past the view the page draws entries.
const OVERDRAW: gpui::Pixels = px(200.);

/// The open playlist: its picture beside its name, owner and facts over Play
/// and its menu, then its entries in order.
pub(crate) struct GpuiPlaylistsPlaylist<
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
> {
    parts: PlaylistParts<H, C, E, I>,
    playlist_id: String,
    /// The head, then one item for each entry.
    list: ListState,
    /// The position ids of the entries, in the playlist's order.
    entries: Vec<String>,
    /// Each entry's focus and where it was drawn, by position id.
    rows: HashMap<String, (FocusHandle, AnchorBounds)>,
    /// The position id of the entry under the pointer.
    hovered: Option<String>,
    play_focus: FocusHandle,
    options_focus: FocusHandle,
    details_focus: FocusHandle,
}

impl<H, C, E, I> GpuiPlaylistsPlaylist<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    pub(crate) fn new(
        parts: PlaylistParts<H, C, E, I>,
        playlist_id: String,
        cx: &mut Context<Self>,
    ) -> Self {
        clear_picks_while_shown(&parts.ui, cx);
        cx.observe(&parts.projections, |this, _, cx| {
            this.follow_entries(cx);
            cx.notify();
        })
        .detach();
        // The picked tracks.
        cx.observe(&parts.ui, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        let mut this = Self {
            parts,
            playlist_id,
            list: ListState::new(1, ListAlignment::Top, OVERDRAW),
            entries: Vec::new(),
            rows: HashMap::new(),
            hovered: None,
            play_focus: cx.focus_handle(),
            options_focus: cx.focus_handle(),
            details_focus: cx.focus_handle(),
        };
        this.follow_entries(cx);
        this
    }

    /// The entries show under the head, which says whether the person's
    /// entries move, so none show before it.
    fn follow_entries(&mut self, cx: &mut Context<Self>) {
        let projections = self.parts.projections.read(cx);
        let entries = match projections.playlist_head().answer().flatten() {
            Some(_) => projections.playlist_entries().answer().flatten(),
            None => None,
        };
        let ids: Vec<String> =
            entries.into_iter().flatten().map(|entry| entry.position_id.clone()).collect();
        if ids == self.entries {
            return;
        }
        splice_items(&self.list, 1, &self.entries, &ids);
        self.rows.retain(|id, _| ids.contains(id));
        for id in &ids {
            self.rows
                .entry(id.clone())
                .or_insert_with(|| (cx.focus_handle(), AnchorBounds::default()));
        }
        self.entries = ids;
    }

    /// Play the playlist from the entry `position` names, or from its first.
    fn play(&self, position: Option<String>, shuffle: bool) -> WindowAction {
        let library = self.parts.library.clone();
        let commands = self.parts.commands.clone();
        let playlist = self.playlist_id.clone();
        Rc::new(move |window, cx| {
            let play =
                library.playback().play_playlist(playlist.clone(), position.clone(), shuffle);
            commands.play(play, window, cx);
        })
    }

    fn remove(&self, position: String) -> WindowAction {
        let library = self.parts.library.clone();
        let commands = self.parts.commands.clone();
        let playlist = self.playlist_id.clone();
        Rc::new(move |window, cx| {
            let write = library.playlist_writes().remove_entry(playlist.clone(), position.clone());
            commands.run(write, window, cx, |(), _| {});
        })
    }

    /// Ask before the playlist is deleted, and go back to the list once it is.
    fn confirm_delete(&self, name: SharedString) -> WindowAction {
        let parts = self.parts.clone();
        let playlist = self.playlist_id.clone();
        Rc::new(move |window, cx| {
            let (library, commands, ui) =
                (parts.library.clone(), parts.commands.clone(), parts.ui.clone());
            let playlist = playlist.clone();
            let delete = move |window: &mut Window, cx: &mut gpui::App| {
                let write = library.playlist_writes().delete(playlist.clone());
                let (ui, deleted) = (ui.clone(), playlist.clone());
                commands.run(write, window, cx, move |(), cx| {
                    ui.update(cx, |ui, cx| ui.playlist_deleted(&deleted, cx));
                });
            };
            let alert = delete_playlist_confirmation(parts.strings.read(cx), &name, delete);
            parts.stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
        })
    }

    fn head(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let read = self.parts.projections.read(cx).playlist_head();
        let Some(head) = read.answer().flatten() else {
            // The read is local: nothing shows until it arrives.
            return match read.error() {
                Some(error) => read_failure(
                    error,
                    &self.details_focus,
                    &self.parts.stack,
                    &self.parts.strings,
                    theme,
                    cx,
                ),
                None => div().into_any_element(),
            };
        };
        let BridgePlaylistHead { summary, .. } = head;
        let strings = self.parts.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let name = SharedString::from(summary.card.name.clone());
        let duration = summary.total_duration.as_ref().map(|total| total.text(strings));
        let facts = FactList::joined(
            [Some(strings.count_label(&summary.card.track_count).as_ref()), duration.as_deref()],
            strings,
        );
        let owner = summary.yours.then(|| PlaylistOwnerActions {
            edit: {
                let (ui, playlist_id) = (self.parts.ui.clone(), self.playlist_id.clone());
                Rc::new(move |_, cx| {
                    let request = SheetRequest::EditPlaylist { playlist_id: playlist_id.clone() };
                    ui.update(cx, |ui, cx| ui.present_sheet(request, cx));
                })
            },
            delete: self.confirm_delete(name.clone()),
        });
        let header = GpuiPlaylistHeader {
            name,
            facts: facts.into(),
            sharing: summary.header_sharing,
            play: Control::new(
                "playlist-play",
                text!(strings, Localizable, "Play"),
                &self.play_focus,
            ),
            on_play: self.play(None, false),
            options: GpuiMoreMenu {
                control: Control::new(
                    "playlist-options",
                    text!(strings, Localizable, "Playlist options"),
                    &self.options_focus,
                ),
                look: MoreMenuLook::Boxed,
                concealed: false,
                entries: GpuiPlaylistsMenu { shuffle: self.play(None, true), owner }
                    .lines(self.parts.strings.clone()),
                stack: self.parts.stack.clone(),
                theme,
            }
            .into_any_element(),
        };
        let person = summary.owner.clone();
        let cover = summary.card.cover.clone();
        let picture = PlaylistPicture {
            side: GpuiPlaylistHeader::PICTURE_SIDE,
            radius: ThemeRadius::COVER,
            theme,
        };
        let images = &self.parts.images;
        let (picture, owner) = self.parts.strings.update(cx, |strings, cx| {
            let id = "playlist-picture".into();
            let turn = ImageTurn::Visible;
            let picture = picture.load(id, &cover, turn, images, strings, window, cx);
            let id = "playlist-owner".into();
            let owner =
                GpuiPersonTag::load(id, &person, true, theme, direction, images, window, cx);
            (picture, owner)
        });
        let header = header.element(picture, owner, theme, self.parts.strings.read(cx), cx);
        // Entries that could not be read are said under the head, where their
        // rows would be.
        let failed = self.parts.projections.read(cx).playlist_entries().error().map(|error| {
            read_failure(
                error,
                &self.details_focus,
                &self.parts.stack,
                &self.parts.strings,
                theme,
                cx,
            )
        });
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::SECTION)
            .child(header)
            .children(failed)
            .into_any_element()
    }

    fn entry(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let projections = self.parts.projections.read(cx);
        let yours = projections
            .playlist_head()
            .answer()
            .flatten()
            .expect("entries show under a read head")
            .summary
            .yours;
        let entry: &BridgePlaylistEntryRow =
            &projections.playlist_entries().answer().flatten().expect("a listed entry was read")
                [index];
        let position = entry.position_id.clone();
        let track = entry.track_row.track.clone();
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let mut row = GpuiTrackRow::listed(
            (ElementId::from("playlist-entry"), SharedString::from(position.clone())),
            &track,
            entry.track_row.current,
            TrackRowListed { who: None, lift: TrackRowLift::Resting, bleed: false, remove: None },
            strings,
        );
        row.lead = TrackRowLead::Hanging {
            text: Some(entry.number.to_string().into()),
            width: GpuiPlaylistPage::NUMBER_WIDTH,
        };
        row.picked = self.parts.ui.read(cx).picked_tracks(cx).contains(&track.track_id);
        row.hover = self.hovered.as_ref() == Some(&position);
        row.rating = self.parts.actions.shown_rating(&track.track_id, track.rating, cx);
        let title = row.title.clone();
        let images = &self.parts.images;
        let drawn = self.parts.strings.update(cx, |strings, cx| {
            row.load(ImageTurn::Visible, images, theme, strings, window, cx)
        });
        let (focus, anchor) = self.rows[&position].clone();
        let play = self.play(Some(position.clone()), false);
        let removal = yours.then(|| TrackRemoval::FromPlaylist(self.remove(position.clone())));
        let list = BridgeTrackList::Playlist { playlist_id: self.playlist_id.clone() };
        let hovered = position.clone();
        let double_click = play.clone();
        let selector = format!("entry-{position}");
        let view = div()
            .id((ElementId::from("entry"), SharedString::from(position)))
            .debug_selector(|| selector)
            .track_focus(&focus.clone().tab_stop(true))
            .role(Role::ListItem)
            .aria_label(title)
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                if *over {
                    this.hovered = Some(hovered.clone());
                } else if this.hovered.as_ref() == Some(&hovered) {
                    this.hovered = None;
                }
                cx.notify();
            }))
            .on_click(move |event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    double_click(window, cx);
                }
            })
            .child(drawn);
        // The owner's drag of a row moves it, so only another person's entries
        // drag their tracks out.
        let view = self.parts.actions.attach_picks(
            view,
            track.track_id.clone(),
            list.clone(),
            !yours,
            window,
            cx,
        );
        let listing = TrackListing { list, play: Some(play), removal };
        self.parts
            .actions
            .attach_menu(view, ListedTrackRow::Listed { track, listing }, focus, anchor)
            .into_any_element()
    }
}

impl<H, C, E, I> Render for GpuiPlaylistsPlaylist<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let head = cx.processor(|this: &mut Self, (), window, cx| this.head(window, cx));
        let entry =
            cx.processor(|this: &mut Self, index, window, cx| this.entry(index, window, cx));
        GpuiPlaylistPage { list: self.list.clone() }.element(
            move |window, cx| head((), window, cx),
            move |index, window, cx| entry(index, window, cx),
        )
    }
}
