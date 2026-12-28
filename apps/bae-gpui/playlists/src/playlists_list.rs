//! The side pane's Playlists tab: the Mac's `MacPlaylistsList`.

use std::{collections::HashMap, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, FactList, Label},
    text,
    theme::ThemeSpace,
    BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls, LibrarySessionHandle, PlaylistWrites};
use bae_gpui_bae_kit_views::{splice_changed, view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_library_kit::{
    Dropped, GpuiLibraryRow, LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace,
    LibraryRowPress, LibraryRowShown,
};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, list, px, AnyElement, AppContext, Context, ElementId, Entity, FocusHandle, IntoElement,
    ListAlignment, ListState, ParentElement, Render, Styled, Window,
};

use crate::{playlists_playlist::GpuiPlaylistsPlaylist, read_failure::read_failure, PlaylistParts};

/// How far past the view the list draws rows.
const OVERDRAW: gpui::Pixels = px(200.);

/// The open playlist's id, and its page.
type OpenPage<H, C, E, I> = (String, Entity<GpuiPlaylistsPlaylist<H, C, E, I>>);

/// Every playlist the library shows on this device, by name, or the open
/// playlist's page.
///
/// Its parent embeds it uncached, and it embeds the page uncached, because inside
/// a cached view a change of one row renders each row on screen.
pub struct GpuiPlaylistsList<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    parts: PlaylistParts<H, C, E, I>,
    list: ListState,
    /// The playlists' ids, in the list's order.
    ids: Vec<String>,
    focus: HashMap<String, FocusHandle>,
    /// The playlist whose row a drag is over.
    dropping: Option<String>,
    /// The open playlist's page, which each other playlist opened replaces.
    page: Option<OpenPage<H, C, E, I>>,
}

impl<H, C, E, I> GpuiPlaylistsList<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    pub fn new(
        parts: PlaylistParts<H, C, E, I>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let reads = parts.library.playlist_reads();
        parts.projections.update(cx, |store, cx| store.activate_playlists(&*reads, cx));
        cx.observe(&parts.projections, |this, _, cx| {
            this.follow_rows(cx);
            cx.notify();
        })
        .detach();
        cx.observe_in(&parts.ui, window, |this, _, window, cx| {
            this.follow_open_playlist(window, cx);
        })
        .detach();
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        cx.on_release(|this, cx| {
            this.parts.projections.update(cx, |store, cx| drop(store.dismiss_playlist(cx)));
        })
        .detach();
        let mut this = Self {
            parts,
            list: ListState::new(0, ListAlignment::Top, OVERDRAW),
            ids: Vec::new(),
            focus: HashMap::new(),
            dropping: None,
            page: None,
        };
        this.follow_rows(cx);
        this.follow_open_playlist(window, cx);
        this
    }

    fn follow_rows(&mut self, cx: &mut Context<Self>) {
        let Some(Some(rows)) = self.parts.projections.read(cx).playlists().answer() else {
            return;
        };
        let ids: Vec<String> = rows.iter().map(|row| row.playlist.id.clone()).collect();
        if ids == self.ids {
            return;
        }
        splice_changed(&self.list, 0, &self.ids, &ids);
        self.focus.retain(|id, _| ids.contains(id));
        for id in &ids {
            self.focus.entry(id.clone()).or_insert_with(|| cx.focus_handle());
        }
        self.ids = ids;
    }

    /// Read and show the page of the playlist the window has open, or the list
    /// with none.
    fn follow_open_playlist(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let open = self.parts.ui.read(cx).open_playlist_id().map(str::to_owned);
        if open.as_ref() == self.page.as_ref().map(|(id, _)| id) {
            return;
        }
        self.page = open.map(|id| {
            let reads = self.parts.library.playlist_reads();
            self.parts
                .projections
                .update(cx, |store, cx| store.show_playlist(id.clone(), &*reads, cx));
            let (parts, shown) = (self.parts.clone(), id.clone());
            (id, cx.new(|cx| GpuiPlaylistsPlaylist::new(parts, shown, window, cx)))
        });
        if self.page.is_none() {
            self.parts.projections.update(cx, |store, cx| drop(store.dismiss_playlist(cx)));
        }
        cx.notify();
    }

    /// Mark the row of `playlist` while a drag is over it.
    fn drag_over(&mut self, playlist: &str, over: bool, cx: &mut Context<Self>) {
        let marked = self.dropping.as_deref() == Some(playlist);
        if over != marked {
            self.dropping = over.then(|| playlist.to_owned());
            cx.notify();
        }
    }

    /// Add what was dropped to the end of `playlist`.
    fn append(
        &mut self,
        playlist: String,
        dropped: Dropped,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dropping = None;
        cx.notify();
        let read = self.parts.actions.dropped_tracks(&dropped);
        let writes = self.parts.library.playlist_writes();
        let write = async move { writes.append_tracks(playlist, read.await?).await };
        self.parts.commands.run(write, window, cx, |(), _| {});
    }

    fn row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let strings = self.parts.strings.read(cx);
        let theme = self.parts.theme.read(cx).theme();
        let rows = self.parts.projections.read(cx).playlists().answer().flatten();
        let listed = &rows.expect("a listed row was read")[index];
        let (playlist, yours) = (&listed.playlist, listed.yours);
        let id = playlist.id.clone();
        let subtitle = FactList::joined(
            [
                Some(strings.count_label(&playlist.track_count).as_ref()),
                Some(playlist.sharing.label(strings).as_ref()),
            ],
            strings,
        );
        let ui = self.parts.ui.clone();
        let opened = id.clone();
        let row = GpuiLibraryRow {
            id: (ElementId::from("playlist"), gpui::SharedString::from(id.clone())).into(),
            face: LibraryRowFace::Shown(LibraryRowShown {
                picture: LibraryRowPicture::Playlist(playlist.cover.clone()),
                title: playlist.name.clone().into(),
                subtitle: Some(subtitle.into()),
                chip: None,
                action: LibraryRowAction::Opens(LibraryRowPress {
                    perform: Rc::new(move |_, cx| {
                        ui.update(cx, |ui, cx| ui.open_playlist(opened.clone(), cx));
                    }),
                    focus: self.focus[&id].clone(),
                }),
                selected: false,
                dropping: cx.has_active_drag() && self.dropping.as_deref() == Some(id.as_str()),
                not_in_library: false,
            }),
            place: LibraryRowPlace::List,
        };
        let images = &self.parts.images;
        let row = self.parts.strings.update(cx, |strings, cx| {
            row.load(BridgePictureTurn::Visible, images, theme, strings, window, cx)
        });
        let item = div().px(ThemeSpace::RELATED).pb(ThemeSpace::HAIRLINE).child(row);
        // Only the person's own playlists take tracks.
        if !yours {
            return item.into_any_element();
        }
        let (followed, taken) = (cx.weak_entity(), cx.weak_entity());
        let (over, appended) = (id.clone(), id);
        let item = Dropped::follow_on(item, move |bounds, pointer, cx| {
            // A released list marks no row.
            followed.update_unless_released(cx, |list, cx| {
                list.drag_over(&over, bounds.contains(&pointer), cx);
            });
        });
        Dropped::take_on(item, move |dropped, window, cx| {
            // A released list takes no drop.
            taken.update_unless_released(cx, |list, cx| {
                list.append(appended.clone(), dropped, window, cx);
            });
        })
        .into_any_element()
    }

    /// What the list says with no playlist: nothing until core says whether
    /// the person can make one.
    fn empty(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let permission = self.parts.projections.read(cx).can_create_playlist();
        if let Some(error) = permission.error().cloned() {
            return Some(self.failure(&error, window, cx));
        }
        let can_create = permission.answer().flatten()?.can_create;
        let strings = self.parts.strings.read(cx);
        let title = if can_create {
            text!(strings, Localizable, "No playlists")
        } else {
            text!(strings, Localizable, "Playlists appear once you have a profile.")
        };
        let title = title.into_owned().into();
        let pane = GpuiContentUnavailable { title, description: None, actions: Vec::new() };
        let theme = self.parts.theme.read(cx).theme();
        Some(pane.element(theme, cx).into_any_element())
    }

    fn failure(
        &self,
        error: &DisplayError,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let library = self.parts.library.clone();
        let projections = self.parts.projections.clone();
        let retry: WindowAction = Rc::new(move |_, cx| {
            let reads = library.playlist_reads();
            projections.update(cx, |store, cx| store.retry_playlists(&*reads, cx));
        });
        let theme = self.parts.theme.read(cx).theme();
        read_failure(error, retry, &self.parts.stack, &self.parts.strings, theme, window, cx)
    }
}

impl<H, C, E, I> Render for GpuiPlaylistsList<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        if let Some((_, page)) = &self.page {
            // The side pane's body sets the page in from its edge.
            return div().size_full().px(ThemeSpace::RELATED).child(page.clone());
        }
        let projections = self.parts.projections.read(cx);
        let (rows, empty) = (projections.playlists(), projections.playlists_empty());
        let error = rows.error().or(empty.error()).cloned();
        let answers = (rows.answer().flatten().is_some(), empty.answer().flatten().copied());
        let content = match (error, answers) {
            (Some(error), _) => Some(self.failure(&error, window, cx)),
            (None, (true, Some(true))) => self.empty(window, cx),
            (None, (true, Some(false))) => Some(
                list(
                    self.list.clone(),
                    cx.processor(|this: &mut Self, index, window, cx| this.row(index, window, cx)),
                )
                .size_full()
                .into_any_element(),
            ),
            // The first value is a local read; nothing shows until it arrives.
            _ => None,
        };
        div().size_full().children(content)
    }
}
