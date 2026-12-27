//! The open playlist's page in the side pane: the Mac's `MacPlaylistPage`.

use std::{collections::HashMap, rc::Rc};

use bae_gpui_album_tracks::GpuiTrackRow;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DisplayError, FactList},
    text,
    theme::{ThemeRadius, ThemeSpace},
    BridgeBesideEntry, BridgeError, BridgeInsertPlace, BridgePlaylistEntryRow, BridgePlaylistHead,
    ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageCore, LibraryCalls, LibrarySessionHandle, Playback, PlaylistWrites,
};
use bae_gpui_bae_kit_views::{
    control::Control, splice_changed, view_work_counter::ViewWorkCounter, PresentationId,
    WindowAction,
};
use bae_gpui_components::{
    GpuiMoreMenu, GpuiPersonTag, GpuiQueueInsertLine, MoreMenuLook, PlaylistPicture,
};
use bae_gpui_library_kit::{clear_picks_while_shown, delete_playlist_confirmation};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave, ui_store::SheetRequest};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, AnyView, App, AppContext, Context, Entity,
    FocusHandle, InteractiveElement, IntoElement, ListAlignment, ListState, ParentElement, Render,
    SharedString, StyleRefinement, Styled, Window,
};

mod playlist_drops;

use playlist_drops::PendingDrop;

use crate::{
    playlist_entry_view::{EntryEditing, PlaylistEntryView},
    playlists_menu::{GpuiPlaylistsMenu, PlaylistOwnerActions},
    read_failure::read_failure,
    GpuiPlaylistHeader, GpuiPlaylistPage, PlaylistParts,
};

/// How far past the view the page draws entries.
const OVERDRAW: gpui::Pixels = px(200.);

/// The open playlist: its picture beside its name, owner and facts over Play
/// and its menu, then its entries in order.
///
/// Its parent embeds it uncached, because inside a cached parent a change of one
/// row renders each row on screen.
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
    /// The position ids of the entries, in the order the page shows.
    entries: Vec<String>,
    /// Whether the entries read under the head of a playlist of the person's own.
    yours: bool,
    /// The place the drag under way would drop into.
    over: Option<BridgeInsertPlace>,
    /// The drop whose write is running.
    pending: Option<PendingDrop>,
    /// The views of the entries that have been drawn, by position id.
    rows: HashMap<String, Entity<PlaylistEntryView<H, C, E, I>>>,
    /// The alert that asked last before the delete.
    confirmation: Option<PresentationId>,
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
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        clear_picks_while_shown(&parts.ui, cx);
        cx.observe_in(&parts.projections, window, |this, _, window, cx| {
            this.follow_page(cx);
            this.end_entry_drag_unless_yours(window, cx);
            cx.notify();
        })
        .detach();
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        cx.on_release_in(window, |page, window, cx| page.close_overlays(window, cx)).detach();
        let mut this = Self {
            parts,
            playlist_id,
            list: ListState::new(1, ListAlignment::Top, OVERDRAW),
            entries: Vec::new(),
            yours: false,
            over: None,
            pending: None,
            rows: HashMap::new(),
            confirmation: None,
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
    /// holds returns the pane to the list, as soon as either read says so.
    fn follow_page(&mut self, cx: &mut Context<Self>) {
        let projections = self.parts.projections.read(cx);
        let (head, entries) = (projections.playlist_head(), projections.playlist_entries());
        if head.answered_missing() || entries.answered_missing() {
            let playlist = &self.playlist_id;
            self.parts.ui.update(cx, |ui, cx| ui.playlist_deleted(playlist, cx));
            return;
        }
        self.yours = self.read_page(cx).is_some_and(|(head, _)| head.summary.yours);
        // A drag over a playlist that stops being the person's own has no place to drop into,
        // and no pointer move may follow to say so.
        if !self.yours {
            self.over = None;
        }
        let shown = self.shown_entries(cx);
        let ids: Vec<String> = shown.iter().map(|entry| entry.position_id.clone()).collect();
        let drawn: Vec<_> = shown
            .iter()
            .filter_map(|entry| Some((self.rows.get(&entry.position_id)?.clone(), entry.clone())))
            .collect();
        let editing = self.editing();
        if ids != self.entries {
            splice_changed(&self.list, 1, &self.entries, &ids);
            self.rows.retain(|id, _| ids.contains(id));
            self.entries = ids;
        }
        for (row, entry) in drawn {
            row.update(cx, |row, cx| row.show(&entry, editing, cx));
        }
    }

    /// A drag of an entry ends as soon as the playlist stops being the person's own, with no
    /// pointer move or release to say so. GPUI lets go of the dragged copy, which puts the row
    /// back.
    fn end_entry_drag_unless_yours(&self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.yours && self.rows.values().any(|row| row.read(cx).lifted()) {
            cx.stop_active_drag(window);
        }
    }

    /// The page's head and entries, once both are read and neither has failed.
    fn read_page<'a>(
        &self,
        cx: &'a App,
    ) -> Option<(&'a BridgePlaylistHead, &'a [BridgePlaylistEntryRow])> {
        let projections = self.parts.projections.read(cx);
        let (head, entries) = (projections.playlist_head(), projections.playlist_entries());
        if head.error().is_some() || entries.error().is_some() {
            return None;
        }
        Some((head.answer().flatten()?, entries.answer().flatten()?))
    }

    /// The entries the page shows, in order: while a move's write runs, the
    /// rows as the move left them, else the rows read. None shows in place of a
    /// read that failed.
    fn shown_entries<'a>(&'a self, cx: &'a App) -> &'a [BridgePlaylistEntryRow] {
        let Some((_, entries)) = self.read_page(cx) else { return &[] };
        match &self.pending {
            Some(PendingDrop::Move(rows)) => rows,
            _ => entries,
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

    /// Ask before the playlist is deleted. The page shows the playlist until the delete ends,
    /// and one that succeeds goes back to the list.
    fn ask_to_delete(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let parts = &self.parts;
        let (library, commands, ui) =
            (parts.library.clone(), parts.commands.clone(), parts.ui.clone());
        let projections = parts.projections.clone();
        let playlist = self.playlist_id.clone();
        let delete = move |window: &mut Window, cx: &mut App| {
            let write = library.playlist_writes().delete(playlist.clone());
            let report = commands.report(window);
            let (ui, deleted) = (ui.clone(), playlist.clone());
            let answered = move |result: Result<(), BridgeError>, cx: &mut App| match result {
                Ok(()) => ui.update(cx, |ui, cx| ui.playlist_deleted(&deleted, cx)),
                Err(error) => report(&error, cx),
            };
            projections.update(cx, |store, cx| {
                store.delete_playlist(playlist.clone(), write, answered, cx);
            });
        };
        let alert = delete_playlist_confirmation(parts.strings.read(cx), name, delete);
        self.confirmation = parts.stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
    }

    /// Close what the page opened and is still open.
    fn close_overlays(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(confirmation) = self.confirmation.take() {
            self.parts.stack.update(cx, |stack, cx| stack.withdraw(confirmation, window, cx));
        }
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
        let BridgePlaylistHead { summary, empty } = head;
        let strings = self.parts.strings.read(cx);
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
            delete: {
                let (page, name) = (cx.weak_entity(), name.clone());
                Rc::new(move |window, cx| {
                    // A released page has closed, with its menu.
                    page.update_unless_released(cx, |page, cx| {
                        page.ask_to_delete(&name, window, cx)
                    });
                })
            },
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
            let owner = GpuiPersonTag::load(id, &person, true, theme, images, window, cx);
            (picture, owner)
        });
        let header = header.element(picture, owner, theme, self.parts.strings.read(cx), cx);
        // A playlist of the person's own with no entries keeps a place that
        // takes dropped tracks.
        let room = (self.yours && empty).then(|| {
            let marked = self.line(cx) == Some(BridgeInsertPlace::Start);
            div().h(ThemeSpace::PAGE).when(marked, |room| {
                let line = div().debug_selector(|| "playlist-insert-line".into());
                room.child(line.child(GpuiQueueInsertLine::element(theme)))
            })
        });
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
            .children(room)
            .into_any_element()
    }

    /// The view of the entry at `index`, made when the list first draws it,
    /// with the line of a drop beside it.
    fn entry(&mut self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let position_id = self.entries[index].clone();
        let row = match self.rows.get(&position_id) {
            Some(row) => row.clone(),
            None => {
                let entry = self.shown_entries(cx)[index].clone();
                let editing = self.editing();
                let (parts, playlist) = (self.parts.clone(), self.playlist_id.clone());
                let row = cx.new(|cx| PlaylistEntryView::new(parts, playlist, entry, editing, cx));
                self.rows.insert(position_id.clone(), row.clone());
                row
            }
        };
        let size = StyleRefinement::default().w_full().h(GpuiTrackRow::LISTED_HEIGHT);
        let line = self.line(cx);
        let marks = |place| line == Some(BridgeInsertPlace::Beside { place });
        let before = marks(BridgeBesideEntry::Before { position_id: position_id.clone() });
        let after = marks(BridgeBesideEntry::After { position_id });
        let theme = self.parts.theme.read(cx).theme();
        let mark = move || {
            div()
                .debug_selector(|| "playlist-insert-line".into())
                .absolute()
                .left_0()
                .right_0()
                .child(GpuiQueueInsertLine::element(theme))
        };
        div()
            .relative()
            .child(AnyView::from(row).cached(size))
            .when(before, |item| item.child(mark().top_0()))
            .when(after, |item| item.child(mark().bottom_0()))
            .into_any_element()
    }

    /// What the person can do to the entries now.
    fn editing(&self) -> EntryEditing {
        match (&self.pending, self.yours) {
            (_, false) => EntryEditing::Theirs,
            (None, true) => EntryEditing::Open,
            (Some(PendingDrop::Add(_)), true) => EntryEditing::Adding,
            (Some(PendingDrop::Move(_)), true) => EntryEditing::Moving,
        }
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
        let page = GpuiPlaylistPage { list: self.list.clone() }.element(
            move |window, cx| head((), window, cx),
            move |index, window, cx| entry(index, window, cx),
        );
        Self::take_drops(div().size_full().child(page), cx)
    }
}
