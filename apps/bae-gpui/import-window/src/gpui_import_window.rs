//! The Import section: the list of folders beside the pane for what is selected in it, the
//! lightbox over a folder's images, and the folders a person drops on it.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    theme::GpuiWindowTheme,
    BridgeError, BridgeImportDestination, BridgeSingleSelection,
};
use bae_gpui_bae_kit_services::{
    ConfigStore, ImageCore, ImageStore, ImportPictureReads, PersonSources, PreviewAudio,
    ReleaseEditing,
};
use bae_gpui_bae_kit_store::{OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, AlertButtonRole, AlertRequest, PopUpChoose, PresentationId,
    Presentations, WindowAction,
};
use bae_gpui_components::{EditingCommitCommands, OpenWebPage};
use bae_gpui_import_confirmation::{CoverServices, ViewInLibrary};
use bae_gpui_release_editing::{
    AlbumSearchServices, FindOnlineBrowserParts, GpuiImportFolder, GpuiImportFolderImported,
    GpuiImportFolderImporting, GpuiImportFolderSkipped, ImportFolderHost,
    ImportFolderImportedParts, ImportFolderImportingParts, ImportFolderParts, ImportFolderPlaces,
    ImportFolderSkippedParts, ImportMappingServices, OpenDocumentOfCandidate,
    OpenImagesOfCandidate, PeoplePickerServices, ReportFileManagerError, SavedReleaseEditorParts,
};
use bae_gpui_services::{
    app_error_alert::ShowWordedError,
    candidate_action_label::CandidateActionLabel,
    candidate_picks::CandidatePicks,
    commit_fields::{CommitFields, SendFieldTexts},
    desktop_subscriptions::{ImportSelectionObservation, InvalidCandidateSelectionObservation},
    file_manager::ShowInFileManager,
    import_folder_entry::ImportFolderEntry,
    import_list_slot::{ImportListSlot, ImportRows},
    import_selection::ImportSelection,
    import_store::ImportStore,
    importer::{Importer, ImporterWrites},
    settings_navigation::SettingsNavigation,
    ui_store::{self, UiStore},
};
use gpui::{
    div, px, AnyElement, AnyView, App, AppContext, Context, Entity, ExternalPaths,
    InteractiveElement, IntoElement, ParentElement, Render, Styled, Subscription, Window, WindowId,
};

use crate::{
    gpui_import_list_failed::{failed_list_actions, GpuiImportListFailed},
    gpui_import_pane::{GpuiImportPane, ImportPaneViews},
    GpuiImportBulk, GpuiImportSidebar, ImportCandidateCommands, ImportCombinedSourceView,
    ImportFilePanels, ImportListRowEnvironment, ImportListSplit, ImportSidebarActions,
    ImportSidebarStores, PerformOffer, ReportBug, RevealFolder,
};

/// What the pane beside the list keeps when the window is at its smallest width.
pub const IMPORT_PANE_FLOOR: f32 = 489.;

/// What the section asks of the window around it.
pub struct ImportWindowHost {
    pub file_panels: ImportFilePanels,
    pub show_folder: ShowInFileManager,
    pub reveal: RevealFolder,
    pub report_file_manager: ReportFileManagerError,
    pub view_in_library: ViewInLibrary,
    pub open_web_page: OpenWebPage,
    pub open_settings: WindowAction,
    pub report_bug: ReportBug,
}

/// What the section is built from: the open library's stores and services, what its views draw
/// with, and what it asks of the window around it.
pub struct GpuiImportWindowParts<E, I: Importer, P: PreviewAudio, S, H: ImageCore> {
    importer: Arc<I>,
    /// The importer's writes to the folders, which the list's commands and the pane share.
    writes: ImporterWrites,
    preview_audio: Arc<P>,
    import_store: Entity<ImportStore>,
    list: Entity<ImportListSlot>,
    rows: Entity<ImportRows>,
    selection: Entity<ImportSelection>,
    ui: Entity<UiStore>,
    settings: Entity<SettingsNavigation>,
    observation: Entity<ImportSelectionObservation>,
    invalid_observation: Entity<InvalidCandidateSelectionObservation>,
    picks: Entity<CandidatePicks<I>>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// Where the menus, sheets and alerts open.
    stack: Entity<Presentations>,
    images: ImageStore<H>,
    /// The upload streams a Done row's line reads.
    outbox: Entity<OutboxStore>,
    browser: FindOnlineBrowserParts<I, H>,
    /// Stores the field with the focus, which the browser's commits ask too.
    editing: EditingCommitCommands,
    people: PeoplePickerServices<S, H>,
    albums: AlbumSearchServices,
    covers: CoverServices<H>,
    pictures: Rc<dyn ImportPictureReads>,
    editor: SavedReleaseEditorParts<E, I, S, H>,
    config: ConfigStore,
    folder_entry: Rc<ImportFolderEntry>,
    host: ImportWindowHost,
    unanswered: UnansweredCount,
}

impl<E, I: Importer, P: PreviewAudio, S, H: ImageCore> GpuiImportWindowParts<E, I, P, S, H> {
    #[expect(clippy::too_many_arguments, reason = "what the section's views are built from")]
    pub fn new(
        importer: Arc<I>,
        writes: ImporterWrites,
        preview_audio: Arc<P>,
        import_store: Entity<ImportStore>,
        list: Entity<ImportListSlot>,
        rows: Entity<ImportRows>,
        selection: Entity<ImportSelection>,
        ui: Entity<UiStore>,
        settings: Entity<SettingsNavigation>,
        observation: Entity<ImportSelectionObservation>,
        invalid_observation: Entity<InvalidCandidateSelectionObservation>,
        picks: Entity<CandidatePicks<I>>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        stack: Entity<Presentations>,
        images: ImageStore<H>,
        outbox: Entity<OutboxStore>,
        browser: FindOnlineBrowserParts<I, H>,
        editing: EditingCommitCommands,
        people: PeoplePickerServices<S, H>,
        albums: AlbumSearchServices,
        covers: CoverServices<H>,
        pictures: Rc<dyn ImportPictureReads>,
        editor: SavedReleaseEditorParts<E, I, S, H>,
        config: ConfigStore,
        folder_entry: Rc<ImportFolderEntry>,
        host: ImportWindowHost,
        unanswered: UnansweredCount,
    ) -> Self {
        Self {
            importer,
            writes,
            preview_audio,
            import_store,
            list,
            rows,
            selection,
            ui,
            settings,
            observation,
            invalid_observation,
            picks,
            theme,
            strings,
            stack,
            images,
            outbox,
            browser,
            editing,
            people,
            albums,
            covers,
            pictures,
            editor,
            config,
            folder_entry,
            host,
            unanswered,
        }
    }
}

/// What the section draws.
#[derive(PartialEq)]
enum Content {
    /// The library's watched folders have not been read.
    Reading,
    /// The list could not be read.
    Failed(BridgeError),
    NoWatchedFolders,
    Folders,
}

fn content(import_store: &Entity<ImportStore>, list: &Entity<ImportListSlot>, cx: &App) -> Content {
    if let Some(error) = list.read(cx).failure() {
        return Content::Failed(error.clone());
    }
    match import_store.read(cx).summary() {
        None => Content::Reading,
        Some(summary) if summary.has_watched_folders => Content::Folders,
        Some(_) => Content::NoWatchedFolders,
    }
}

/// What a folder's lightbox is opened with.
struct FolderImages<H> {
    pictures: Rc<dyn ImportPictureReads>,
    covers: CoverServices<H>,
    /// The open lightbox's sheet.
    sheet: Option<PresentationId>,
}

pub struct GpuiImportWindow<H: ImageCore> {
    import_store: Entity<ImportStore>,
    list: Entity<ImportListSlot>,
    ui: Entity<UiStore>,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    sidebar: Entity<GpuiImportSidebar<H>>,
    split: Entity<ImportListSplit>,
    folder_entry: Rc<ImportFolderEntry>,
    images: FolderImages<H>,
    content: Content,
    /// The one selected row, which a new selection changes.
    single: Option<BridgeSingleSelection>,
    _subscriptions: [Subscription; 6],
}

impl<H: ImageCore> GpuiImportWindow<H> {
    pub fn new<E, I, P, S>(
        parts: GpuiImportWindowParts<E, I, P, S, H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        E: ReleaseEditing + 'static,
        I: Importer,
        P: PreviewAudio,
        S: PersonSources,
    {
        let GpuiImportWindowParts {
            importer,
            writes,
            preview_audio,
            import_store,
            list,
            rows,
            selection,
            ui,
            settings,
            observation,
            invalid_observation,
            picks,
            theme,
            strings,
            stack,
            images,
            outbox,
            browser,
            editing,
            people,
            albums,
            covers,
            pictures,
            editor,
            config,
            folder_entry,
            host,
            unanswered,
        } = parts;
        let ImportWindowHost {
            file_panels,
            show_folder,
            reveal,
            report_file_manager,
            view_in_library,
            open_web_page,
            open_settings,
            report_bug,
        } = host;
        let settings_config = config.config().clone();
        let percents = import_store.read(cx).import_percents().clone();
        let (list_images, list_percents) = (images.clone(), percents.clone());
        let window_id = window.window_handle().window_id();
        let commit: CommitFields = {
            let editing = editing.clone();
            Rc::new(move |cx| editing.commit_active_edits(cx))
        };
        let send_texts: SendFieldTexts = {
            let editing = editing.clone();
            Rc::new(move |cx| editing.send_active_texts(cx))
        };
        let mapping = Rc::new(ImportMappingServices::new(
            importer.clone(),
            observation.clone(),
            picks,
            commit.clone(),
            writes.clone(),
            preview_audio,
            open_document(importer.clone(), &ui, &strings, unanswered.clone()),
            Self::open_images_action(cx),
            report_in(window_id, &ui),
            strings.clone(),
            unanswered.clone(),
        ));
        let commands = cx.new(|_| {
            ImportCandidateCommands::new(
                importer.clone(),
                selection.clone(),
                ui.clone(),
                strings.clone(),
                send_texts,
                writes.clone(),
                reveal,
                unanswered.clone(),
            )
        });
        let perform = ask_or_perform(commands.clone(), stack.clone(), strings.clone());
        let select_destination = select_destination(importer.clone(), &ui, &strings, unanswered);
        let places = ImportFolderPlaces {
            show_in_queue: {
                let ui = ui.clone();
                Rc::new(move |key, _, cx| {
                    ui.update(cx, |ui, cx| ui.navigate_to_import_candidate(key, cx));
                })
            },
            show_folder,
            report: report_file_manager,
        };
        let host = ImportFolderHost {
            places: places.clone(),
            view_in_library: view_in_library.clone(),
            open_web_page,
            select_destination: select_destination.clone(),
            import: {
                let commands = commands.clone();
                Rc::new(move |key, window, cx| {
                    commands.update(cx, |commands, cx| commands.start_import(key, window, cx));
                })
            },
        };

        let found = cx.new(|cx| {
            let parts = ImportFolderParts::new(
                host,
                mapping.clone(),
                writes,
                browser,
                editing,
                people,
                albums,
                images.clone(),
                covers.clone(),
                pictures.clone(),
                config.clone(),
                stack.clone(),
                strings.clone(),
                theme.clone(),
            );
            GpuiImportFolder::new(parts, window, cx)
        });
        let importing = cx.new(|cx| {
            let parts = ImportFolderImportingParts::new(
                mapping.clone(),
                observation.clone(),
                places.clone(),
                percents,
                images.clone(),
                strings.clone(),
                theme.clone(),
            );
            GpuiImportFolderImporting::new(parts, cx)
        });
        let imported = cx.new(|cx| {
            let parts = ImportFolderImportedParts::new(
                mapping.clone(),
                observation.clone(),
                places.clone(),
                editor,
                view_in_library,
                stack.clone(),
                strings.clone(),
                theme.clone(),
            );
            GpuiImportFolderImported::new(parts, window, cx)
        });
        let skipped = cx.new(|cx| {
            let parts = ImportFolderSkippedParts::new(
                mapping,
                invalid_observation.clone(),
                places,
                images,
                stack.clone(),
                strings.clone(),
                theme.clone(),
            );
            GpuiImportFolderSkipped::new(parts, cx)
        });
        let several = cx.new(|cx| {
            GpuiImportBulk::new(
                selection.clone(),
                config,
                stack.clone(),
                strings.clone(),
                theme.clone(),
                select_destination,
                perform.clone(),
                cx,
            )
        });
        let combined = cx.new(|cx| {
            ImportCombinedSourceView::new(
                observation.clone(),
                commands.clone(),
                stack.clone(),
                strings.clone(),
                theme.clone(),
                cx,
            )
        });
        let views = ImportPaneViews {
            combined_height: combined.read(cx).height().clone(),
            combined: combined.into(),
            found: found.into(),
            importing: importing.into(),
            imported: imported.into(),
            skipped: skipped.into(),
            several: several.into(),
        };
        let pane = cx.new(|cx| {
            GpuiImportPane::new(
                selection.clone(),
                observation,
                invalid_observation,
                views,
                strings.clone(),
                theme.clone(),
                cx,
            )
        });

        let row_environment = ImportListRowEnvironment::new(
            theme.clone(),
            strings.clone(),
            list_images,
            list_percents,
            outbox,
            stack.clone(),
        );
        let stores = ImportSidebarStores::new(
            import_store.clone(),
            list.clone(),
            rows,
            selection.clone(),
            ui.clone(),
            settings_config.clone(),
            settings,
        );
        let actions = ImportSidebarActions::new(
            commands,
            perform,
            folder_entry.clone(),
            file_panels,
            open_settings,
            report_bug,
        );
        let sidebar =
            cx.new(|cx| GpuiImportSidebar::new(row_environment, stores, actions, window, cx));
        let split = cx.new(|cx| {
            ImportListSplit::new(
                AnyView::from(sidebar.clone()),
                AnyView::from(pane),
                px(IMPORT_PANE_FLOOR),
                theme.clone(),
                strings.clone(),
                cx,
            )
        });

        let subscriptions = [
            cx.observe(&import_store, |view, _, cx| view.follow(cx)),
            cx.observe(&list, |view, _, cx| view.follow(cx)),
            cx.observe_in(&selection, window, |view, selection, window, cx| {
                view.follow_selection(&selection, window, cx)
            }),
            // The invitation to add a folder offers the Discogs key while there is none.
            cx.observe(&settings_config, |view, _, cx| {
                if view.content == Content::NoWatchedFolders {
                    cx.notify();
                }
            }),
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
        ];
        // The window's stack holds the lightbox, so the section takes it along when it goes.
        cx.on_release_in(window, |view, window, cx| view.close_images(window, cx)).detach();
        let content = content(&import_store, &list, cx);
        let single = single(&selection, cx);
        Self {
            import_store,
            list,
            ui,
            stack,
            strings,
            theme,
            sidebar,
            split,
            folder_entry,
            images: FolderImages { pictures, covers, sheet: None },
            content,
            single,
            _subscriptions: subscriptions,
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let content = content(&self.import_store, &self.list, cx);
        if self.content != content {
            self.content = content;
            cx.notify();
        }
    }

    /// A new selection closes the lightbox over the folder selected before.
    fn follow_selection(
        &mut self,
        selection: &Entity<ImportSelection>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let single = single(selection, cx);
        if self.single != single {
            self.single = single;
            self.close_images(window, cx);
        }
    }

    fn open_images_action(cx: &mut Context<Self>) -> OpenImagesOfCandidate {
        let view = cx.weak_entity();
        Rc::new(move |key, file, window, cx| {
            let opened = view.update(cx, |view, cx| view.open_images(key, file, window, cx));
            if let Err(closed) = opened {
                tracing::debug!(%closed, "No section to show the folder's images over");
            }
        })
    }

    /// Opens the lightbox over the images of the candidate at `key`, at the image with the file
    /// id `file`.
    fn open_images(
        &mut self,
        key: Vec<u8>,
        file: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_images(window, cx);
        let view = cx.weak_entity();
        let dismiss: WindowAction = Rc::new(move |window, cx| {
            // A released section's lightbox went with it.
            view.update_unless_released(cx, |view, cx| view.close_images(window, cx));
        });
        let query = self.images.pictures.folder_images();
        let covers = &self.images.covers;
        let sheet = covers.open_folder_images(&self.stack, key, file, query, dismiss, window, cx);
        self.images.sheet = Some(sheet);
    }

    fn close_images(&mut self, window: &mut Window, cx: &mut App) {
        let Some(sheet) = self.images.sheet.take() else { return };
        self.stack.update(cx, |stack, cx| stack.withdraw(sheet, window, cx));
    }

    /// Takes in each folder the person dropped on the section, and says of anything else why it
    /// cannot be imported.
    fn take_drop(&mut self, paths: &ExternalPaths, window: &Window, cx: &mut Context<Self>) {
        let window = window.window_handle().window_id();
        for path in paths.paths() {
            self.folder_entry.take(window, path, cx);
        }
    }

    fn failed(&self, error: &BridgeError, cx: &App) -> Option<AnyElement> {
        // A cancelled read, or one the closing library ends, has no words.
        let failure: DisplayError = error.display_error(self.strings.read(cx))?;
        let (list, ui) = (self.list.clone(), self.ui.clone());
        let (on_retry, on_details) = failed_list_actions(list, ui, failure.clone());
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.clone();
        let failed = GpuiImportListFailed { failure, theme, strings, on_retry, on_details };
        Some(failed.into_any_element())
    }
}

fn single(selection: &Entity<ImportSelection>, cx: &App) -> Option<BridgeSingleSelection> {
    selection.read(cx).summary()?.single.clone()
}

/// Runs an offered action, asking first where it replaces what a person may have chosen.
fn ask_or_perform<I: Importer>(
    commands: Entity<ImportCandidateCommands<I>>,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
) -> PerformOffer {
    Rc::new(move |offer, window, cx| {
        let asked = commands.update(cx, |commands, cx| commands.request(offer, window, cx));
        let Some(offer) = asked else { return };
        let words = strings.read(cx);
        let title = text!(words, Localizable, "Replace selected metadata?").into_owned();
        let message = text!(
            words,
            Localizable,
            "This replaces metadata and cover choices for the selected folders. Source files and track layout are unchanged."
        )
        .into_owned();
        let label = offer.action.label_with_count(offer.applicable, words);
        let commands = commands.clone();
        let perform: WindowAction = Rc::new(move |window, cx| {
            let offer = offer.clone();
            commands.update(cx, |commands, cx| commands.perform(offer, window, cx));
        });
        let request = AlertRequest::confirmation(
            title.into(),
            Some(message.into()),
            label.into(),
            AlertButtonRole::Destructive,
            words,
            perform,
        );
        stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    })
}

/// Stores where imports go.
fn select_destination<I: Importer>(
    importer: Arc<I>,
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    unanswered: UnansweredCount,
) -> PopUpChoose<BridgeImportDestination> {
    let (ui, strings) = (ui.clone(), strings.clone());
    Rc::new(move |destination, window, cx| {
        let command = importer.clone().set_import_destination(*destination);
        let window = window.window_handle().window_id();
        ui_store::run_command(&unanswered, &ui, &strings, window, command, cx, |(), _| {}).detach();
    })
}

/// Reads a candidate's document and shows it in the window's viewer.
fn open_document<I: Importer>(
    importer: Arc<I>,
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    unanswered: UnansweredCount,
) -> OpenDocumentOfCandidate {
    let (ui, strings) = (ui.clone(), strings.clone());
    Rc::new(move |key, name, file, window, cx| {
        let read = importer.clone().read_candidate_document(key, file);
        let window = window.window_handle().window_id();
        ui.update(cx, |ui, cx| {
            ui.open_document(window, name, read, &unanswered, strings.clone(), cx);
        });
    })
}

/// Tells the person about a failed call of the pane, in the window `window`.
fn report_in(window: WindowId, ui: &Entity<UiStore>) -> ShowWordedError {
    let ui = ui.clone();
    Rc::new(move |error, cx| {
        ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
    })
}

impl<H: ImageCore> Render for GpuiImportWindow<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let blank = || div().size_full().bg(theme.surfaces().surface).into_any_element();
        let shown = match &self.content {
            Content::Reading => blank(),
            Content::Failed(error) => self.failed(error, cx).unwrap_or_else(blank),
            Content::NoWatchedFolders => self.sidebar.read(cx).empty_state(cx).into_any_element(),
            // The split is not cached: a cached view that draws again draws each view in it
            // again, so a step of an import would draw the list.
            Content::Folders => self.split.clone().into_any_element(),
        };
        div()
            .id("import-window")
            .size_full()
            .on_drop(cx.listener(|view, paths: &ExternalPaths, window, cx| {
                view.take_drop(paths, window, cx)
            }))
            .child(shown)
    }
}
