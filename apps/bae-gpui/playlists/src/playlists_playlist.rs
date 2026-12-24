//! The open playlist's page in the side pane: the Mac's `MacPlaylistPage`.

use std::{collections::HashMap, rc::Rc};

use bae_gpui_album_tracks::GpuiTrackRow;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DisplayError, FactList},
    text,
    text_direction::TextDirection,
    theme::{ThemeRadius, ThemeSpace},
    BridgePlaylistHead, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageCore, LibraryCalls, LibrarySessionHandle, Playback, PlaylistWrites,
};
use bae_gpui_bae_kit_views::{
    control::Control, splice_changed, view_work_counter::ViewWorkCounter, WindowAction,
};
use bae_gpui_components::{GpuiMoreMenu, GpuiPersonTag, MoreMenuLook, PlaylistPicture};
use bae_gpui_library_kit::{clear_picks_while_shown, delete_playlist_confirmation};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave, ui_store::SheetRequest};
use gpui::{
    div, px, AnyElement, AnyView, AppContext, Context, Entity, FocusHandle, IntoElement,
    ListAlignment, ListState, ParentElement, Render, SharedString, StyleRefinement, Styled, Window,
};

use crate::{
    playlist_entry_view::PlaylistEntryView,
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
    /// The views of the entries that have been drawn, by position id.
    rows: HashMap<String, Entity<PlaylistEntryView<H, C, E, I>>>,
    play_focus: FocusHandle,
    options_focus: FocusHandle,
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
            this.follow_page(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        let mut this = Self {
            parts,
            playlist_id,
            list: ListState::new(1, ListAlignment::Top, OVERDRAW),
            entries: Vec::new(),
            rows: HashMap::new(),
            play_focus: cx.focus_handle(),
            options_focus: cx.focus_handle(),
        };
        this.follow_page(cx);
        this
    }

    /// Follow the two reads of the page. The entries show under the head, which
    /// says whether the playlist is the person's own: only its rows offer Remove
    /// from playlist, and only another person's tracks drag out. So no entry
    /// shows before the head, or in place of a read that failed. A playlist the library no longer
    /// holds returns the pane to the list.
    fn follow_page(&mut self, cx: &mut Context<Self>) {
        let head = self.parts.projections.read(cx).playlist_head();
        if head.error().is_none() && head.answer() == Some(None) {
            let playlist = &self.playlist_id;
            self.parts.ui.update(cx, |ui, cx| ui.playlist_deleted(playlist, cx));
            return;
        }
        let projections = self.parts.projections.read(cx);
        let (head, entries) = (projections.playlist_head(), projections.playlist_entries());
        let failed = head.error().is_some() || entries.error().is_some();
        let (yours, entries) = match (head.answer().flatten(), entries.answer().flatten()) {
            (Some(head), Some(entries)) if !failed => (head.summary.yours, entries.as_slice()),
            _ => (false, [].as_slice()),
        };
        let ids: Vec<String> = entries.iter().map(|entry| entry.position_id.clone()).collect();
        if ids != self.entries {
            splice_changed(&self.list, 1, &self.entries, &ids);
            self.rows.retain(|id, _| ids.contains(id));
            self.entries = ids;
        }
        let drawn: Vec<_> = entries
            .iter()
            .filter_map(|entry| Some((self.rows.get(&entry.position_id)?.clone(), entry.clone())))
            .collect();
        for (row, entry) in drawn {
            row.update(cx, |row, cx| row.show(&entry, yours, cx));
        }
    }

    /// Play the playlist from its first entry.
    fn play(&self, shuffle: bool) -> WindowAction {
        let library = self.parts.library.clone();
        let commands = self.parts.commands.clone();
        let playlist = self.playlist_id.clone();
        Rc::new(move |window, cx| {
            let play = library.playback().play_playlist(playlist.clone(), None, shuffle);
            commands.play(play, window, cx);
        })
    }

    /// Read the page again after one of its reads failed.
    fn retry(&self) -> WindowAction {
        let library = self.parts.library.clone();
        let projections = self.parts.projections.clone();
        let playlist = self.playlist_id.clone();
        Rc::new(move |_, cx| {
            let reads = library.playlist_reads();
            let playlist = playlist.clone();
            projections.update(cx, |store, cx| store.retry_playlist(playlist, &*reads, cx));
        })
    }

    fn failure(
        &self,
        error: &DisplayError,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let retry = self.retry();
        read_failure(error, retry, &self.parts.stack, &self.parts.strings, theme, window, cx)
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
        let read = self.parts.projections.read(cx).playlist_head();
        if let Some(error) = read.error().cloned() {
            return self.failure(&error, window, cx);
        }
        // The read is local: nothing shows until it arrives.
        let Some(head) = read.answer().flatten().cloned() else {
            return div().into_any_element();
        };
        let theme = self.parts.theme.read(cx).theme();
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
                let ui = self.parts.ui.clone();
                let request = SheetRequest::EditPlaylist {
                    playlist_id: self.playlist_id.clone(),
                    name: summary.card.name.clone(),
                    sharing: summary.card.sharing,
                };
                Rc::new(move |_, cx| {
                    let request = request.clone();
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
            on_play: self.play(false),
            options: GpuiMoreMenu {
                control: Control::new(
                    "playlist-options",
                    text!(strings, Localizable, "Playlist options"),
                    &self.options_focus,
                ),
                look: MoreMenuLook::Boxed,
                concealed: false,
                entries: GpuiPlaylistsMenu { shuffle: self.play(true), owner }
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
        let error = self.parts.projections.read(cx).playlist_entries().error().cloned();
        let failed = error.map(|error| self.failure(&error, window, cx));
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::SECTION)
            .child(header)
            .children(failed)
            .into_any_element()
    }

    /// The view of the entry at `index`, made when the list first draws it.
    fn entry(&mut self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let position = &self.entries[index];
        let row = match self.rows.get(position) {
            Some(row) => row.clone(),
            None => {
                let projections = self.parts.projections.read(cx);
                let head = projections.playlist_head().answer().flatten();
                let yours = head.expect("entries show under a read head").summary.yours;
                let entries = projections.playlist_entries().answer().flatten();
                let entry = entries.expect("a listed entry was read")[index].clone();
                let (parts, playlist) = (self.parts.clone(), self.playlist_id.clone());
                let row = cx.new(|cx| PlaylistEntryView::new(parts, playlist, entry, yours, cx));
                self.rows.insert(position.clone(), row.clone());
                row
            }
        };
        let size = StyleRefinement::default().w_full().h(GpuiTrackRow::LISTED_HEIGHT);
        AnyView::from(row).cached(size).into_any_element()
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
        let entry = cx.processor(|this: &mut Self, index, _, cx| this.entry(index, cx));
        GpuiPlaylistPage { list: self.list.clone() }.element(
            move |window, cx| head((), window, cx),
            move |index, window, cx| entry(index, window, cx),
        )
    }
}
