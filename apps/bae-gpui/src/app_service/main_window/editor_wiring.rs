//! What the release editors and the Import section are built from.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_page::{EditedRelease, EditorOpened};
use bae_gpui_bae_kit::{BridgeConfig, BridgeError, BugReporter};
use bae_gpui_bae_kit_services::{ImageCore, Library, LibraryCalls, LibrarySessionHandle, Playback};
use bae_gpui_bae_kit_views::{Presentations, WindowAction};
use bae_gpui_components::{EditingCommitCommands, OpenRecord};
use bae_gpui_import_confirmation::CoverServices;
use bae_gpui_library_kit::show_play_outcome;
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_release_editing::{
    AlbumSearchServices, CatalogSearchParts, FindOnlineWindow, GpuiAlbumEdit, OpenLink,
    PeoplePickerServices, ReleaseCoverWrites, ReleaseEditServices, SavedReleaseEditorParts,
};
use bae_gpui_services::{
    desktop_services::DesktopServices, settings_navigation::SettingsNavigation, ui_store,
    web_links::OpenPage,
};
use gpui::{App, Entity, Window};

use super::open_link;

/// The parts of one window's release editors, which the window makes once.
pub(super) struct EditorWiring<H: DesktopServices + LibraryCalls + ImageCore> {
    pub(super) handle: Arc<H>,
    pub(super) library: Rc<Library<H>>,
    pub(super) covers: CoverServices<H>,
    pub(super) pictures: PictureServices<H::People, H>,
    pub(super) config: Entity<BridgeConfig>,
    pub(super) navigation: Entity<SettingsNavigation>,
    pub(super) open_page: OpenPage,
    pub(super) open_record: OpenRecord,
    pub(super) cover_writes: ReleaseCoverWrites,
    pub(super) cancel_failed: Rc<dyn Fn(BridgeError)>,
    pub(super) stack: Entity<Presentations>,
    pub(super) reporter: Arc<dyn BugReporter>,
}

/// A release editor's parts over the open library.
pub(super) type EditorParts<H> = SavedReleaseEditorParts<
    <H as DesktopServices>::ReleaseEditing,
    <H as DesktopServices>::Importer,
    <H as LibrarySessionHandle>::People,
    H,
>;

impl<H: DesktopServices + LibraryCalls + ImageCore> EditorWiring<H> {
    /// *Edit* of an album page: the editor of `release` in a sheet. `open_settings` opens
    /// Settings on the page its catalog search asks for.
    pub(super) fn open(
        &self,
        release: EditedRelease,
        open_settings: WindowAction,
        opened: EditorOpened,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Task<()> {
        let EditedRelease { release_id, name, album_id } = release;
        let parts = self.editor_parts(open_settings, window, cx);
        GpuiAlbumEdit::open(parts, release_id, name, album_id, opened, window, cx)
    }

    pub(super) fn find_online_window(&self) -> FindOnlineWindow<H> {
        FindOnlineWindow::new(
            self.pictures.images().clone(),
            self.pictures.strings().clone(),
            self.pictures.theme().clone(),
            self.stack.clone(),
            self.navigation.clone(),
            self.pictures.ui().clone(),
        )
    }

    /// Opens a web page, and shows a failure in the window that asked.
    pub(super) fn open_link_in_window(&self) -> OpenLink {
        let (open_page, ui, strings) =
            (self.open_page.clone(), self.pictures.ui().clone(), self.pictures.strings().clone());
        Rc::new(move |url, window, cx| open_link(&open_page, url, &ui, &strings, window, cx))
    }

    pub(super) fn people(&self) -> PeoplePickerServices<H::People, H> {
        let library = self.library.clone();
        PeoplePickerServices::new(
            self.pictures.clone(),
            self.pictures.images().clone(),
            self.pictures.unanswered().clone(),
            Rc::new(move |text| library.artist_search(text)),
        )
    }

    pub(super) fn albums(&self) -> AlbumSearchServices {
        AlbumSearchServices::new(
            self.handle.album_search(self.reporter.clone()),
            self.pictures.theme().clone(),
            self.pictures.strings().clone(),
            self.pictures.unanswered().clone(),
            self.cancel_failed.clone(),
        )
    }

    pub(super) fn editor_parts(
        &self,
        open_settings: WindowAction,
        window: &mut Window,
        cx: &mut App,
    ) -> EditorParts<H> {
        let handle = &self.handle;
        let (ui, strings, theme) =
            (self.pictures.ui(), self.pictures.strings(), self.pictures.theme());
        let unanswered = self.pictures.unanswered().clone();
        let services = ReleaseEditServices::new(
            EditingCommitCommands::new(cx),
            strings.clone(),
            ui.clone(),
            unanswered.clone(),
            self.cancel_failed.clone(),
        );
        let search = CatalogSearchParts::new(
            handle.importer(),
            handle.identify_reads(),
            self.config.clone(),
            self.find_online_window(),
            open_settings,
            self.open_link_in_window(),
        );
        let gallery = {
            let library = self.library.clone();
            Rc::new(move |request| library.release_gallery(request))
        };
        let read_document = {
            let handle = handle.clone();
            Rc::new(move |release, file| handle.read_release_document(release, file))
        };
        let play_track = {
            let (playback, window_id) = (handle.playback(), window.window_handle().window_id());
            let (ui, strings, unanswered) = (ui.clone(), strings.clone(), unanswered.clone());
            Rc::new(move |release: String, track: String, cx: &mut App| {
                let play = playback.clone().play_release(release, Some(track), false);
                let (shown_ui, shown_strings) = (ui.clone(), strings.clone());
                ui_store::run_command(
                    &unanswered,
                    &ui,
                    &strings,
                    window_id,
                    play,
                    cx,
                    move |outcome, cx| {
                        show_play_outcome(outcome, &shown_ui, &shown_strings, window_id, cx)
                    },
                )
                .detach();
            })
        };
        SavedReleaseEditorParts::new(
            handle.release_editing(),
            services,
            search,
            self.stack.clone(),
            theme.clone(),
            self.people(),
            self.albums(),
            self.pictures.images().clone(),
            self.covers.clone(),
            gallery,
            self.cover_writes.clone(),
            read_document,
            self.open_record.clone(),
            play_track,
        )
    }
}
