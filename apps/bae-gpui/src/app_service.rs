use std::{cell::OnceCell, future::Future, path::PathBuf, rc::Rc, sync::Arc, time::SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, diagnostics::BugReports, restore_preference::GpuiRestorePreference,
    strings::Strings, theme::GpuiWindowTheme, BridgeCopyReset, BridgeError,
};
use bae_gpui_bae_kit_services::{
    DeviceStorageStore, HistoryList, HistoryStore, ImageCore, ImageStore, Library,
    LibraryBootstrapHost, LibraryCalls, LibrarySession, LibrarySettings, StorageManagerStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{Presentations, WindowAction};
use bae_gpui_library_kit::{BrowseLists, LibraryBrowseSession};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    desktop_services::DesktopServices,
    desktop_subscriptions::DesktopSubscriptions,
    drag_payload::DragSession,
    file_manager::{file_manager_shower, OpenFolder},
    file_panels::{
        FilePanel, FilePanelError, FilePanelResult, FilePanelSession, FilePanels, PickPath,
    },
    import_folder_entry::{ImportFolderEntry, OpenTarget},
    import_store::ImportStore,
    importer::ImporterWrites,
    kept_library_store::KeptLibraryStore,
    library_name_store::{LibraryNameFollower, LibraryNameStore},
    network_names::ReadNetworkNames,
    output_store::OutputStore,
    outputs::Outputs,
    rating_systems_store::RatingSystemsStore,
    settings_navigation::{SettingsNavigation, SettingsPage},
    sort_language::SortLanguage,
    subsonic_store::SubsonicStore,
    ui_store::{self, UiStore},
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_settings_window::{
    BuildStamp, ChoosePicture, GpuiSettingsWindow, ImportPaneCalls, LibraryRename,
    LibrarySettingsStores, SavePresetEditors, ServerPaneStores, SettingsPaneParts, SyncPageApp,
};
use bae_gpui_storage_manager::{ChooseFolder, GpuiStorageWindow, StorageWindowLibrary};
use gpui::{App, AppContext, BackgroundExecutor, Entity, Subscription, Task, Window, WindowId};

use crate::library_commands::LibraryCommands;

mod main_window;

pub(crate) use main_window::{DrawnMainWindow, ImportSection};

/// The open library's services and stores: the shared ones, and what the desktop app adds to them.
pub(super) struct AppService<H: DesktopServices> {
    shared: bae_gpui_bae_kit_services::AppService<H>,
    library: Rc<Library<H>>,
    browse: Entity<LibraryBrowseSession>,
    /// The library's pictures, which the shared services and the windows show.
    images: ImageStore<H>,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    media: Option<super::media_session::DesktopSession>,
    sort_language: SortLanguage,
    desktop_subscriptions: Entity<DesktopSubscriptions<H>>,
    settings_navigation: Entity<SettingsNavigation>,
    library_name: Entity<LibraryNameStore<H::LibraryName>>,
    rating_systems: Entity<RatingSystemsStore>,
    rating_calls: Arc<H::RatingSystems>,
    /// What this device keeps for the library, which the Settings window shows.
    device_storage: Entity<DeviceStorageStore>,
    automation_calls: Arc<H::Automation>,
    subsonic_calls: Arc<H::SubsonicServer>,
    reporter: BugReports,
    /// What the Settings window's Import pane calls.
    import_calls: ImportPaneCalls<H>,
    /// The save formats' reads and writes and the export queue's controls, one for every
    /// window, made by the first that needs it.
    outputs: OnceCell<Entity<Outputs<H::Outputs>>>,
    /// The editor of each save format that has a sheet or an unanswered write, which the
    /// library's Settings windows share.
    save_preset_editors: SavePresetEditors<H::Outputs>,
    unanswered: UnansweredCount,
    discogs_check: Task<()>,
    /// The wait for core to decide that this copy must reset, once the library shows.
    copy_reset_wait: Option<Task<()>>,
    /// Core's decision that this copy must reset, until the reset runs.
    held_copy_reset: Option<BridgeCopyReset>,
    file_panel_session: FilePanelSession,
    ui_store: Entity<UiStore>,
    /// The Storage Manager's list, selection and queues.
    storage_manager: Entity<StorageManagerStore>,
    /// The edition's preferences folder.
    preferences: PathBuf,
    import_folder_entry: Rc<ImportFolderEntry>,
    /// The importer's writes to the folders, which the Import section's list and pane share.
    importer_writes: ImporterWrites,
    drag_session: Rc<DragSession>,
    /// Whose plays the History tab reads, and their list.
    history: Entity<HistoryStore>,
    history_list: Entity<HistoryList>,
    /// The main window over the library, once its home has shown. It leaves with the service.
    drawn_main_window: Option<DrawnMainWindow>,
    /// The library's name as the list of libraries follows it. A store apart from `library_name`,
    /// whose read the Library pane ends and starts again after a failure, which a second follower
    /// would keep it from doing.
    listed_name: Entity<LibraryNameStore<H::LibraryName>>,
    /// The follow of `listed_name`, from when the main window is made.
    listed_name_follow: Option<(LibraryNameFollower, Subscription)>,
}

impl<H: DesktopServices> AppService<H> {
    /// How many pictures the library has been asked for and has yet to answer.
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub(super) fn unanswered_images(&self) -> usize {
        self.images.unanswered_images()
    }

    pub(super) fn new(
        session: LibrarySession<H>,
        sorts: BrowseSortPreferences,
        pick_path: PickPath,
        root: &super::RootView<impl LibraryBootstrapHost<Handle = H>>,
        unanswered: UnansweredCount,
        cx: &mut App,
    ) -> Self
    where
        H: LibraryCalls,
    {
        let told_language = session.sort_language.clone();
        let alert = root.alert.clone();
        let ui_store = cx.new(|cx| UiStore::new(alert, cx));
        let report = failure_report(&ui_store, &root.strings, root.window.window_id());
        let reporter = root.reporter.bug_reports();
        let library = Rc::new(Library::new(session.handle.clone(), reporter.clone()));
        let images = ImageStore::new(session.handle.clone(), cx.background_executor().clone());
        let shared = bae_gpui_bae_kit_services::AppService::new(
            session,
            library.clone(),
            images.clone(),
            root.strings.clone(),
            root.reporter.message_bugs(),
            reporter.clone(),
            unanswered.clone(),
            report.clone(),
            |operation, error| super::diagnostics::log_failure(operation, error),
            cx,
        );
        let lists = BrowseLists::new(
            library.clone(),
            sorts.clone(),
            &unanswered,
            report.clone(),
            |operation, error| super::diagnostics::log_failure(operation, error),
            cx,
        );
        let browse = LibraryBrowseSession::new(
            library.clone(),
            lists,
            ui_store.clone(),
            unanswered.clone(),
            report.clone(),
            |operation, error| super::diagnostics::log_failure(operation, error),
            cx,
        );
        let storage_manager = {
            let reads = shared.handle().storage_manager_reads(root.reporter.bug_reports());
            let window = root.window.window_id();
            let failed = storage_list_failed(&ui_store, &root.strings, &root.alert, window, cx);
            cx.new(|_| StorageManagerStore::new(reads, unanswered.clone(), failed))
        };
        let preferences = sorts.edition_config().to_owned();
        let handle = shared.handle();
        handle.register_artwork_analyzer(Box::new(root.artwork_analyzer.clone()));
        let settings = handle.settings();
        let import_folder_entry = Rc::new(ImportFolderEntry::new(
            handle.importer(),
            ui_store.clone(),
            root.strings.clone(),
        ));
        let desktop_subscriptions = DesktopSubscriptions::new(
            handle.clone(),
            unanswered.clone(),
            cx.new(|_| ImportStore::default()),
            cx.new(|_| OutputStore::default()),
            shared.outbox_store().clone(),
            shared.download_store().clone(),
            cx.new(|_| SubsonicStore::default()),
            cx.new(|_| KeptLibraryStore::default()),
            sorts,
            ui_store.clone(),
            root.strings.clone(),
            root.reporter.bug_reports(),
            report.clone(),
            |operation, error| super::diagnostics::log_failure(operation, error),
            import_alert(&ui_store, root.window.window_id()),
            cx,
        );
        desktop_subscriptions.update(cx, |subscriptions, cx| subscriptions.start(cx));
        // Core asks Discogs only about a key it couldn't check yet. The person didn't ask for this
        // check, so a failure of it is logged and no alert shows it.
        let mut command = unanswered.command();
        let check = settings.clone().revalidate_discogs_token();
        let discogs_check = cx.spawn(async move |_| {
            if let Err(error) = command.run(check).await {
                super::diagnostics::log_failure("Check the Discogs key again", &error);
            }
        });
        let mut sort_language = SortLanguage::new(
            move |tag| settings.clone().set_sort_language(tag),
            root.strings.clone(),
            told_language,
            unanswered.clone(),
            move |error, cx| report("Apply the library sort language", error, cx),
        );
        sort_language.apply(cx);
        let (history, history_list) = {
            let library = library.clone();
            HistoryStore::new(
                move |member| library.history_list(member),
                unanswered.clone(),
                |error| super::diagnostics::log_failure("Cancel a history read", &error),
                cx,
            )
        };
        let history = cx.new(|_| history);
        browse.update(cx, |browse, cx| browse.start(cx));
        let calls = shared.handle().library_name_calls();
        let library_name = cx.new(|_| LibraryNameStore::new(calls));
        let calls = shared.handle().library_name_calls();
        let listed_name = cx.new(|_| LibraryNameStore::new(calls));
        let rating_systems = cx.new(|_| RatingSystemsStore::default());
        let rating_calls = shared.handle().rating_systems_calls();
        let device_storage = {
            let calls = shared.handle().settings();
            let reporter = root.reporter.bug_reports();
            cx.new(|cx| {
                DeviceStorageStore::new(
                    calls,
                    &unanswered,
                    reporter,
                    |error| super::diagnostics::log_failure("Follow the device storage", &error),
                    cx,
                )
            })
        };
        let automation_calls = shared.handle().automation();
        let subsonic_calls = shared.handle().subsonic();
        let import_calls = ImportPaneCalls::new(
            shared.handle().importer(),
            shared.handle().settings(),
            Rc::new(bae_gpui_services::web_links::open_website),
        );
        Self {
            shared,
            library,
            browse,
            images,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            media: None,
            sort_language,
            desktop_subscriptions,
            settings_navigation: cx.new(|_| SettingsNavigation::default()),
            library_name,
            rating_systems,
            rating_calls,
            device_storage,
            automation_calls,
            subsonic_calls,
            reporter,
            import_calls,
            outputs: OnceCell::new(),
            save_preset_editors: SavePresetEditors::default(),
            unanswered,
            discogs_check,
            copy_reset_wait: None,
            held_copy_reset: None,
            file_panel_session: FilePanelSession::new(pick_path),
            ui_store,
            storage_manager,
            preferences,
            import_folder_entry,
            importer_writes: ImporterWrites::default(),
            drag_session: Rc::new(DragSession::default()),
            history,
            history_list,
            drawn_main_window: None,
            listed_name,
            listed_name_follow: None,
        }
    }

    /// The main window over this library, once its home has shown.
    pub(super) fn drawn_main_window(&self) -> Option<&DrawnMainWindow> {
        self.drawn_main_window.as_ref()
    }

    /// Keeps the main window over this library until the service closes.
    pub(super) fn keep_main_window(&mut self, drawn: DrawnMainWindow) {
        self.drawn_main_window = Some(drawn);
    }

    /// Reads the list of libraries with `reload` as this library's name arrives and each time it
    /// changes, until the library closes. Core answers a rename before the library has the new
    /// name, which a later sync pass gives it, as it gives the name from a rename on another
    /// computer.
    pub(super) fn follow_listed_name(&mut self, reload: Rc<dyn Fn(&mut App)>, cx: &mut App) {
        // None before the first answer, which has no name when the read failed.
        let mut listed = None;
        let changes = cx.observe(&self.listed_name, move |names, cx| {
            let name = names.read(cx).name().map(str::to_owned);
            if listed.as_ref() != Some(&name) {
                listed = Some(name);
                reload(cx);
            }
        });
        let unanswered = &self.unanswered;
        let follower = self.listed_name.update(cx, |names, cx| {
            let on_end_error =
                |error| super::diagnostics::log_failure("Stop reading the library name", &error);
            names.follow(unanswered, on_end_error, cx)
        });
        self.listed_name_follow = Some((follower, changes));
    }

    /// The library's [`Outputs`].
    fn outputs(&self, cx: &mut App) -> Entity<Outputs<H::Outputs>> {
        let outputs = self.outputs.get_or_init(|| {
            let calls = self.shared.handle().outputs();
            cx.new(|_| Outputs::new(calls, self.reporter.clone()))
        });
        outputs.clone()
    }

    /// The services and stores that BaeKit's `AppService` has.
    pub(super) fn shared(&self) -> &bae_gpui_bae_kit_services::AppService<H> {
        &self.shared
    }

    pub(super) fn shared_mut(&mut self) -> &mut bae_gpui_bae_kit_services::AppService<H> {
        &mut self.shared
    }

    /// Tell core the language the app is shown in, unless it was told it last.
    pub(super) fn refresh_sort_language(&mut self, cx: &App) {
        self.sort_language.apply(cx);
    }

    /// Takes the system's media controls. A library this one replaces releases them first.
    pub(super) fn open_media(
        &mut self,
        root: &super::RootView<impl LibraryBootstrapHost<Handle = H>>,
        cx: &mut App,
    ) {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            self.media = root
                .media
                .map(|open| open(&mut self.shared, root.strings.clone(), root.window, cx));
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = (root, cx);
    }

    /// Releases the system's media controls. The task ends once another session can take them.
    pub(super) fn release_media(&mut self, cx: &mut App) -> Option<Task<()>> {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        return self.media.take().map(|media| {
            self.shared.deactivate_media_controls(cx);
            media.close()
        });
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = cx;
            None
        }
    }

    /// Core's decision that this copy of the library is behind and must reset.
    pub(super) fn copy_reset(
        &self,
    ) -> impl Future<Output = Result<BridgeCopyReset, BridgeError>> + use<H>
    where
        H: LibraryCalls,
    {
        use bae_gpui_bae_kit_services::Sync as _;
        self.library.sync().copy_reset()
    }

    /// Keeps `wait`, the wait for that decision, until the library closes.
    pub(super) fn keep_copy_reset_wait(&mut self, wait: Task<()>) {
        self.copy_reset_wait = Some(wait);
    }

    /// Keeps core's decision until its reset runs. A library that closes first drops it, and
    /// core decides again when the library next opens.
    pub(super) fn hold_copy_reset(&mut self, reset: BridgeCopyReset) {
        self.held_copy_reset = Some(reset);
    }

    pub(super) fn take_copy_reset(&mut self) -> Option<BridgeCopyReset> {
        self.held_copy_reset.take()
    }

    /// The store that says in a window what failed.
    pub(super) fn ui_store(&self) -> Entity<UiStore> {
        self.ui_store.clone()
    }

    pub(super) fn show_error(
        &self,
        window: WindowId,
        error: &BridgeError,
        title: Option<String>,
        strings: &Entity<Strings>,
        cx: &mut App,
    ) {
        ui_store::show_error(&self.ui_store, strings, window, error, title, cx);
    }

    /// Take in the folders an open request names, showing each failure in `window`.
    pub(super) fn open_targets(&self, window: WindowId, targets: Vec<OpenTarget>, cx: &mut App) {
        self.import_folder_entry.open(window, targets, cx);
    }

    pub(super) fn open_file_panel<T: Send + 'static>(
        &self,
        panels: &mut FilePanels,
        panel: FilePanel<T>,
        strings: &Strings,
        complete: impl FnOnce(FilePanelResult<T>, &mut Window, &mut App) + 'static,
    ) -> Result<(), FilePanelError> {
        panels.open(&self.file_panel_session, panel, strings, complete)
    }

    pub(super) fn file_panel_session(&self) -> &FilePanelSession {
        &self.file_panel_session
    }

    /// Ends the pickers asked for so far, which then answer as cancelled ones do.
    pub(super) fn end_file_panels(&mut self) {
        self.file_panel_session.end();
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub(super) fn save_playback(&self) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        let handle = self.shared.handle().clone();
        async move { handle.save_playback().await }
    }

    pub(super) fn close(
        mut self,
        background: BackgroundExecutor,
        progress: Option<Arc<H::Closing>>,
        cx: &mut App,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        let media = self.release_media(cx);
        drop(self.drawn_main_window);
        let name_end = self.listed_name_follow.and_then(|(follower, changes)| {
            drop(changes);
            self.listed_name.update(cx, |names, cx| names.suspend(follower, cx))
        });
        drop(self.listed_name);
        drop(self.discogs_check);
        drop(self.copy_reset_wait);
        if self.held_copy_reset.is_some() {
            tracing::debug!(target: "bae_gpui", "The library closes, so no copy reset runs");
        }
        drop(self.file_panel_session);
        drop(self.drag_session);
        drop(self.import_folder_entry);
        drop(self.importer_writes);
        let browse_ends = self.browse.update(cx, LibraryBrowseSession::suspend);
        drop(self.browse);
        let history_ends = self.history_list.update(cx, |list, _| list.suspend());
        drop(self.history_list);
        drop(self.history);
        drop(self.library_name);
        drop(self.rating_systems);
        let storage_end = self.device_storage.update(cx, |storage, cx| storage.suspend(cx));
        drop(self.device_storage);
        drop(self.images);
        drop(self.library);
        let sort_write = self.sort_language.close();
        let desktop_ends = self.desktop_subscriptions.update(cx, DesktopSubscriptions::stop);
        drop(self.desktop_subscriptions);
        drop(self.ui_store);
        let shared = self.shared.close(background, progress, cx);
        async move {
            if let Some(media) = media {
                media.await;
            }
            for read in desktop_ends {
                read.wait().await;
            }
            if let Some(write) = sort_write {
                write.await;
            }
            for read in browse_ends {
                read.wait().await;
            }
            if let Some(read) = name_end {
                read.wait().await;
            }
            storage_end.wait().await;
            for read in history_ends {
                read.wait().await;
            }
            shared.await
        }
    }
}

/// Logs a failure of `operation` and shows it in `window`, also once the library has closed.
pub(super) fn failure_report(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
) -> impl Fn(&'static str, &BridgeError, &mut App) + Clone + 'static {
    // A write that core answers after its library closed still has its failure to show.
    let ui = ui.clone();
    let strings = strings.clone();
    move |operation, error, cx| {
        super::diagnostics::log_failure(operation, error);
        ui_store::show_error(&ui, &strings, window, error, None, cx);
    }
}

/// What the Storage Manager's store does when a read of its list fails: logs the failure and
/// shows it in the window used last, else in `main_window`. As on the Mac, the window used last
/// is the Storage Manager while the person acts there.
pub fn storage_list_failed(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    alert: &Entity<AppErrorAlert>,
    main_window: WindowId,
    cx: &App,
) -> impl Fn(BridgeError) + 'static {
    let (ui, strings, alert) = (ui.clone(), strings.clone(), alert.clone());
    let later = cx.to_async();
    move |error| {
        let (ui, strings, alert) = (ui.clone(), strings.clone(), alert.clone());
        // The store hands on a failure while it is being updated.
        later
            .spawn(async move |cx| {
                cx.update(|cx| {
                    let window = alert.read(cx).last_used().unwrap_or(main_window);
                    let report = failure_report(&ui, &strings, window);
                    report("Read the storage list", &error, cx)
                })
            })
            .detach();
    }
}

/// Shows in `window` the rows an action over the import list failed on.
fn import_alert(
    ui: &Entity<UiStore>,
    window: WindowId,
) -> impl Fn(DisplayError, &mut App) + 'static {
    let ui = ui.clone();
    move |error, cx| ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx))
}

impl<H: DesktopServices + LibraryCalls> AppService<H> {
    /// The open library's commands, over its stores.
    pub(super) fn library_commands(
        &self,
        strings: Entity<Strings>,
        cx: &App,
    ) -> LibraryCommands<H> {
        LibraryCommands::new(
            self.library.clone(),
            self.shared.playback_readings(),
            self.shared.config_store().config().clone(),
            self.browse.clone(),
            self.ui_store.clone(),
            self.shared.membership_store().read(cx).self_is_admin().clone(),
            strings,
            self.unanswered.clone(),
        )
    }

    /// Reads this library's name, then opens the sheet that renames it on `presentations`,
    /// those of `window`.
    pub(super) fn rename_library(
        &self,
        presentations: Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> Task<()> {
        let report = failure_report(&self.ui_store, &strings, window.window_handle().window_id());
        let parts = SettingsPaneParts::new(
            strings,
            theme,
            presentations,
            self.shared.config_store().config().clone(),
            self.unanswered.clone(),
            self.ui_store.clone(),
            Rc::new(report),
        );
        LibraryRename::new(self.library_name.clone(), self.library.clone(), parts).open(window, cx)
    }

    /// Shows `page` in the Settings window, as another window of the app does.
    pub(super) fn select_settings_page(&self, page: SettingsPage, cx: &mut App) {
        self.settings_navigation.update(cx, |navigation, cx| {
            navigation.select(page);
            cx.notify();
        });
    }
}

impl<H: DesktopServices + LibraryCalls + ImageCore> AppService<H> {
    /// The content of this library's Settings window in `window`, whose theme
    /// `theme` is.
    pub(super) fn settings_window(
        &self,
        strings: Entity<Strings>,
        restore: Entity<GpuiRestorePreference>,
        sync_page: SyncPageApp,
        theme: Entity<GpuiWindowTheme>,
        alert: Entity<AppErrorAlert>,
        bundled_fonts: bool,
        build: BuildStamp,
        network_names: ReadNetworkNames,
        choose_picture: ChoosePicture,
        open_folder: OpenFolder,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<GpuiSettingsWindow> {
        let report = failure_report(&self.ui_store, &strings, window.window_handle().window_id());
        let subsonic = self.desktop_subscriptions.read(cx).subsonic_store().clone();
        let library_stores = LibrarySettingsStores::new(
            self.library_name.clone(),
            self.rating_systems.clone(),
            self.rating_calls.clone(),
            self.desktop_subscriptions.read(cx).kept_library_store().clone(),
        );
        let servers = ServerPaneStores::new(
            self.automation_calls.clone(),
            self.subsonic_calls.clone(),
            subsonic,
            network_names,
            self.reporter.clone(),
        );
        let outputs = self.outputs(cx);
        cx.new(|cx| {
            GpuiSettingsWindow::new(
                &self.shared,
                library_stores,
                self.device_storage.clone(),
                self.import_calls.clone(),
                outputs,
                self.save_preset_editors.clone(),
                self.images.clone(),
                choose_picture,
                open_folder,
                self.library.clone(),
                strings,
                theme,
                bundled_fonts,
                alert,
                self.ui_store.clone(),
                Rc::new(report),
                self.unanswered.clone(),
                self.settings_navigation.clone(),
                restore,
                sync_page,
                build,
                servers,
                window,
                cx,
            )
        })
    }

    /// Show this library in the Storage Manager's `view`, which `window` shows. `open_settings`
    /// shows Settings and `choose_folder` a folder panel.
    pub(super) fn open_in_storage_window(
        &self,
        view: &Entity<GpuiStorageWindow>,
        open_settings: WindowAction,
        choose_folder: ChooseFolder,
        window: &mut Window,
        cx: &mut App,
    ) {
        let outputs = self.outputs(cx);
        let handle = self.shared.handle();
        let config_store = self.shared.config_store();
        let inspector = handle.clone();
        let library = StorageWindowLibrary {
            inspector_reads: Box::new(move || inspector.storage_reads()),
            release_editor: handle.release_editor(),
            sync: self.library.sync(),
            downloads: self.library.downloads(),
            outputs,
            home: config_store.home().clone(),
            config: config_store.config().clone(),
            last_save_preset: config_store.last_save_preset().clone(),
            time_zone: self.shared.device_time_zone().clone(),
            outbox: self.shared.outbox_store().clone(),
            download_store: self.shared.download_store().clone(),
            output_store: self.desktop_subscriptions.read(cx).output_store().clone(),
            ui: self.ui_store.clone(),
            settings: self.settings_navigation.clone(),
            open_settings,
            choose_folder,
            show_in_file_manager: file_manager_shower(&self.reporter),
            preferences: self.preferences.clone(),
            clock: Rc::new(SystemTime::now),
        };
        let (manager, images) = (self.storage_manager.clone(), self.images.clone());
        let unanswered = self.unanswered.clone();
        view.update(cx, |view, cx| {
            view.open_library(manager, images, unanswered, library, window, cx)
        });
    }
}
