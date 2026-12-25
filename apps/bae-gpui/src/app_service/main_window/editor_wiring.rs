//! The release editors and the Import section, built from the window's [`EditorWiring`].

use std::{path::Path, rc::Rc};

use bae_gpui_album_page::{EditedRelease, EditorOpened};
use bae_gpui_bae_kit::{bridge_words::DisplayError, diagnostics::report_bug};
use bae_gpui_bae_kit_services::{
    ImageCore, ImportErrorReporter, LibraryCalls, LibrarySessionHandle, Playback,
};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_import_window::{GpuiImportWindow, GpuiImportWindowParts, ImportWindowHost};
use bae_gpui_library_kit::show_play_outcome;
use bae_gpui_release_editing::{
    AlbumSearchServices, CatalogSearchParts, FindOnlineBrowserParts, FindOnlineWindow,
    GpuiAlbumEdit, OpenLink, PeoplePickerServices, ReleaseEditServices, SavedReleaseEditorParts,
};
use bae_gpui_services::{
    candidate_picks::{follow_picks, CandidatePicks},
    commit_fields::CommitFields,
    desktop_services::DesktopServices,
    file_manager::{show_in_file_manager, FileManagerError},
    ui_store,
};
use gpui::{AnyView, App, AppContext, Subscription, Window};

use super::{open_link, EditorWiring};
use crate::{app_service::AppService, diagnostics::log_failure, gpui_main_window::MainWindowHost};

/// A release editor's parts over the open library.
pub(super) type EditorParts<H> = SavedReleaseEditorParts<
    <H as DesktopServices>::ReleaseEditing,
    <H as DesktopServices>::Importer,
    <H as LibrarySessionHandle>::People,
    H,
>;

/// The Import section's view, and what keeps its picks in step with its pane.
pub(crate) struct ImportSection {
    pub(crate) view: AnyView,
    _follows: [Subscription; 2],
}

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
        let EditedRelease { release_id, title, album_id } = release;
        let parts = self.editor_parts(open_settings, window, cx);
        GpuiAlbumEdit::open(parts, release_id, title, album_id, opened, window, cx)
    }

    /// The Import section over the open library of `service`.
    pub(super) fn import_section(
        &self,
        service: &AppService<H>,
        host: &MainWindowHost,
        window: &mut Window,
        cx: &mut App,
    ) -> ImportSection {
        let outbox = service.shared.outbox_store().clone();
        let config = service.shared.config_store().clone();
        let folder_entry = service.import_folder_entry.clone();
        let subscriptions = service.desktop_subscriptions.read(cx);
        let import_store = subscriptions.import_store().clone();
        let (list, rows) = subscriptions.import_list();
        let (list, rows) = (list.clone(), rows.clone());
        let selection = subscriptions.import_selection().clone();
        let observation = subscriptions.import_selection_observation().clone();
        let invalid_observation = subscriptions.invalid_selection_observation().clone();

        let handle = &self.handle;
        let importer = handle.importer();
        let ui = self.pictures.ui().clone();
        let strings = self.pictures.strings().clone();
        let theme = self.pictures.theme().clone();
        let images = self.pictures.images().clone();
        let unanswered = self.pictures.unanswered().clone();
        let window_id = window.window_handle().window_id();
        // A read or a command that failed, which the window's alert says.
        let failed: ImportErrorReporter = {
            let (ui, strings) = (ui.clone(), strings.clone());
            Rc::new(move |error, cx| {
                log_failure("Find a release for a folder", &error);
                ui_store::show_error(&ui, &strings, window_id, &error, None, cx);
            })
        };
        let picks = cx.new(|_| {
            CandidatePicks::new(
                importer.clone(),
                strings.clone(),
                unanswered.clone(),
                failed.clone(),
                |error| log_failure("Cancel a pick's steps", &error),
            )
        });
        // Why a picked release was refused, once the list that shows it is gone.
        let refused = {
            let ui = ui.clone();
            move |error: DisplayError, cx: &mut App| {
                ui.update(cx, |ui, cx| ui.show_error(window_id, error, None, cx));
            }
        };
        let follows = follow_picks(&picks, &observation, refused, cx);
        let editing = EditingCommitCommands::new(cx);
        let commit: CommitFields = {
            let editing = editing.clone();
            Rc::new(move |cx| editing.commit_active_edits(cx))
        };
        let open_settings = host.open_settings.clone();
        let browser = FindOnlineBrowserParts::new(
            importer.clone(),
            unanswered.clone(),
            handle.identify_reads(),
            observation.clone(),
            picks.clone(),
            commit,
            self.config.clone(),
            self.find_online_window(),
            open_settings.clone(),
            self.open_link_in_window(),
            failed,
            self.cancel_failed.clone(),
        );
        let report_file_manager = {
            let (ui, strings) = (ui.clone(), strings.clone());
            Rc::new(move |error: FileManagerError, _: &mut Window, cx: &mut App| {
                let line = error.message(strings.read(cx)).into_owned();
                ui.update(cx, |ui, cx| ui.show_error(window_id, DisplayError::new(line), None, cx));
            })
        };
        let section_host = ImportWindowHost {
            file_panels: host.import_file_panels.clone(),
            show_folder: {
                let reporter = self.reporter.clone();
                Rc::new(move |folder, window, cx| {
                    show_in_file_manager(folder, reporter.as_ref(), window, cx)
                })
            },
            reveal: Rc::new(|folder: &Path, cx: &mut App| cx.reveal_path(folder)),
            report_file_manager,
            view_in_library: {
                let ui = ui.clone();
                Rc::new(move |album: &str, _: &mut Window, cx: &mut App| {
                    let album = album.to_owned();
                    ui.update(cx, |ui, cx| ui.navigate_to_album(album, None, None, cx));
                })
            },
            open_record: self.open_record.clone(),
            open_settings: open_settings.clone(),
            report_bug: {
                let reporter = self.reporter.clone();
                Rc::new(move |detail| {
                    report_bug(reporter.as_ref(), "Import window", detail, detail)
                })
            },
        };
        let parts = GpuiImportWindowParts::new(
            importer,
            service.importer_writes.clone(),
            handle.preview_audio(),
            import_store,
            list,
            rows,
            selection,
            ui,
            self.navigation.clone(),
            observation,
            invalid_observation,
            picks,
            theme,
            strings,
            self.stack.clone(),
            images,
            outbox,
            browser,
            editing,
            self.people(),
            self.albums(),
            self.covers.clone(),
            handle.import_pictures(),
            self.editor_parts(open_settings, window, cx),
            config,
            folder_entry,
            section_host,
            unanswered,
        );
        let view = cx.new(|cx| GpuiImportWindow::new(parts, window, cx)).into();
        ImportSection { view, _follows: follows }
    }

    fn find_online_window(&self) -> FindOnlineWindow<H> {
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
    fn open_link_in_window(&self) -> OpenLink {
        let (open_page, ui, strings) =
            (self.open_page.clone(), self.pictures.ui().clone(), self.pictures.strings().clone());
        Rc::new(move |url, window, cx| open_link(&open_page, url, &ui, &strings, window, cx))
    }

    fn people(&self) -> PeoplePickerServices<H::People, H> {
        let library = self.library.clone();
        PeoplePickerServices::new(
            self.pictures.clone(),
            self.pictures.images().clone(),
            self.pictures.unanswered().clone(),
            Rc::new(move |text| library.artist_search(text)),
        )
    }

    fn albums(&self) -> AlbumSearchServices {
        AlbumSearchServices::new(
            self.handle.album_search(self.reporter.clone()),
            self.pictures.theme().clone(),
            self.pictures.strings().clone(),
            self.pictures.unanswered().clone(),
            self.cancel_failed.clone(),
        )
    }

    fn editor_parts(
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
