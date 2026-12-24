//! The Import section of the main window.

use std::{path::Path, rc::Rc};

use bae_gpui_bae_kit::{bridge_words::DisplayError, diagnostics::report_bug, BridgeError};
use bae_gpui_bae_kit_services::{ConfigStore, ImageCore, LibraryCalls};
use bae_gpui_bae_kit_store::OutboxStore;
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_import_window::{GpuiImportWindow, GpuiImportWindowParts, ImportWindowHost};
use bae_gpui_release_editing::FindOnlineBrowserParts;
use bae_gpui_services::{
    candidate_picks::{follow_picks, CandidatePicks},
    commit_fields::CommitFields,
    desktop_services::DesktopServices,
    desktop_subscriptions::DesktopSubscriptions,
    file_manager::{show_in_file_manager, FileManagerError},
    import_folder_entry::ImportFolderEntry,
    ui_store,
};
use gpui::{AnyView, App, AppContext, Entity, Subscription, Window};

use super::editor_wiring::EditorWiring;
use crate::{diagnostics::log_failure, gpui_main_window::MainWindowHost};

/// What the Import section reads of the open library that the editors do not.
pub(super) struct ImportStores<H: DesktopServices> {
    pub(super) subscriptions: Entity<DesktopSubscriptions<H>>,
    pub(super) outbox: Entity<OutboxStore>,
    pub(super) config: ConfigStore,
    pub(super) folder_entry: Rc<ImportFolderEntry>,
}

/// The Import section's view, and what keeps its picks in step with its pane.
pub(crate) struct ImportSection {
    pub(crate) view: AnyView,
    _follows: [Subscription; 2],
}

impl<H: DesktopServices + LibraryCalls + ImageCore> EditorWiring<H> {
    pub(super) fn import_section(
        &self,
        stores: ImportStores<H>,
        host: &MainWindowHost,
        window: &mut Window,
        cx: &mut App,
    ) -> ImportSection {
        let ImportStores { subscriptions, outbox, config, folder_entry } = stores;
        let subscriptions = subscriptions.read(cx);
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
        let failed: Rc<dyn Fn(BridgeError, &mut App)> = {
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
        let follows = follow_picks(&picks, &observation, cx);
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
}
