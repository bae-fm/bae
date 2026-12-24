//! Playlist views in the side pane.

mod playlist_entry_view;
mod playlist_header;
mod playlist_page;
mod playlist_sheet;
mod playlist_sheets;
mod playlists_list;
mod playlists_menu;
mod playlists_pane_lead;
mod playlists_playlist;
mod read_failure;

pub use playlist_header::GpuiPlaylistHeader;
pub use playlist_page::GpuiPlaylistPage;
pub use playlist_sheets::GpuiPlaylistSheets;
pub use playlists_list::GpuiPlaylistsList;
pub use playlists_pane_lead::{
    GpuiPlaylistsPaneLead, GpuiPlaylistsPaneLeadContainer, PlaylistsPaneShown,
};

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, Library, LibraryProjectionStore, LibrarySessionHandle,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_library_kit::{Commands, ListedTrackActions};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave, ui_store::UiStore};
use gpui::Entity;

/// What the playlist views read and write through: the open library's services, and the look and
/// pictures of the window that shows its playlists. The views are this crate's modules, so only
/// they read the fields.
pub struct PlaylistParts<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    library: Rc<Library<H>>,
    ui: Entity<UiStore>,
    projections: Entity<LibraryProjectionStore>,
    /// The menus, picks and drags of the entries' tracks.
    actions: ListedTrackActions<H, C, E>,
    /// Runs the calls and shows their failures.
    commands: Rc<Commands>,
    images: ImageStore<I>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    /// The window's menus and alerts.
    stack: Entity<Presentations>,
}

impl<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore>
    PlaylistParts<H, C, E, I>
{
    pub fn new(
        library: Rc<Library<H>>,
        ui: Entity<UiStore>,
        projections: Entity<LibraryProjectionStore>,
        actions: ListedTrackActions<H, C, E>,
        commands: Rc<Commands>,
        images: ImageStore<I>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        stack: Entity<Presentations>,
    ) -> Self {
        Self { library, ui, projections, actions, commands, images, strings, theme, stack }
    }
}

impl<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> Clone
    for PlaylistParts<H, C, E, I>
{
    fn clone(&self) -> Self {
        Self {
            library: self.library.clone(),
            ui: self.ui.clone(),
            projections: self.projections.clone(),
            actions: self.actions.clone(),
            commands: self.commands.clone(),
            images: self.images.clone(),
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            stack: self.stack.clone(),
        }
    }
}

/// What a playlist sheet writes through, and the look of its window.
struct PlaylistSheetParts<H: LibrarySessionHandle> {
    library: Rc<Library<H>>,
    ui: Entity<UiStore>,
    unanswered: UnansweredCount,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    stack: Entity<Presentations>,
}

impl<H: LibrarySessionHandle> Clone for PlaylistSheetParts<H> {
    fn clone(&self) -> Self {
        Self {
            library: self.library.clone(),
            ui: self.ui.clone(),
            unanswered: self.unanswered.clone(),
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            stack: self.stack.clone(),
        }
    }
}
