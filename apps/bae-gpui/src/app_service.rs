use std::{cell::RefCell, future::Future, rc::Rc, sync::Arc};

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
use bae_gpui_bae_kit::AppHandle;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeMembersView,
};
use bae_gpui_bae_kit_services::{
    close_library, read_device_zone, CastStart, CastStore, CommonSources, CommonSubscriptions,
    ConfigStore, DeviceTimeZone, ImageStore, ImportAnswer, Library, LibraryProjectionStore,
    LibraryRemovalHost, LibrarySession, LibrarySessionHandle, LibrarySettings, MembershipStore,
    PlaybackStore, SyncActivityStore, SyncStatusStore,
};
use bae_gpui_bae_kit_store::{
    Delivery, DownloadStore, LatestStream, OutboxStore, ScreenSubscription, UnansweredCount,
};
use bae_gpui_services::{
    drag_payload::DragSession,
    file_panels::{FilePanel, FilePanelError, FilePanelResult, FilePanelSession, FilePanels},
    import_folder_entry::{ImportFolderEntry, OpenTarget},
    subsonic_store::SubsonicStore,
    ui_store::{self, UiStore},
};
use gpui::{
    div, AnyElement, App, AppContext, BackgroundExecutor, Context, Entity, IntoElement,
    ParentElement, Render, Styled, Task, Window, WindowId,
};

pub(super) struct AppService<H: LibrarySessionHandle> {
    library_id: String,
    handle: Arc<H>,
    settings: Arc<H::Settings>,
    library: Library<H>,
    images: ImageStore<H>,
    device_time_zone: DeviceTimeZone,
    profile: Entity<CurrentProfile>,
    playback_store: Entity<PlaybackStore>,
    casting: Entity<CastStart>,
    subscriptions: Entity<CommonSubscriptions>,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    media: Option<super::media_session::PlayerMediaSession>,
    zone_refresh: Option<Task<()>>,
    sort_language: Rc<RefCell<Option<String>>>,
    sort_refresh: Option<Task<()>>,
    membership: Entity<MembershipStore<H::MembershipReads>>,
    _subsonic_store: Entity<SubsonicStore>,
    subsonic_read: ScreenSubscription,
    file_panel_session: FilePanelSession,
    ui: Entity<UiStore>,
    folders: ImportFolderEntry,
    projection: Entity<LibraryProjectionStore>,
    drag_session: DragSession,
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    unanswered: UnansweredCount,
}

impl<H: LibrarySessionHandle> AppService<H> {
    pub(super) fn new(
        library_id: String,
        session: LibrarySession<H>,
        root: &super::RootView<impl LibraryRemovalHost<Handle = H>>,
        cx: &mut App,
    ) -> Self {
        let LibrarySession {
            handle,
            seed,
            config,
            sort_language,
            device_time_zone,
            device_time_zone_error,
        } = session;
        handle.register_artwork_analyzer(Box::new(root.artwork_analyzer.clone()));
        let unanswered = UnansweredCount::default();
        if let Some(error) = device_time_zone_error {
            super::diagnostics::log_failure("Read the playback time zone", &error);
        }
        let (track_buffered, buffered_feed) = LatestStream::track_buffered(
            handle.feed_track_buffered(),
            |error, _| super::diagnostics::log_failure("Read buffered playback ranges", &error),
            cx,
        );
        let playback_store = cx.new(|cx| {
            PlaybackStore::new(
                track_buffered,
                unanswered.clone(),
                |error| super::diagnostics::log_failure("Cancel an upcoming queue read", &error),
                cx,
            )
        });
        let alert = root.alert.clone();
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        let report = failure_report(&ui, &root.strings, root.window.window_id());
        let config_store = ConfigStore::new(config, seed.saving, seed.recorded_storage, cx);
        let sync_status_store = SyncStatusStore::new(cx);
        let sync_activity_store = SyncActivityStore::new(cx);
        let outbox_store = cx.new(|_| OutboxStore::new(seed.uploads_paused));
        let download_store = cx.new(|_| DownloadStore::new(false));
        let cast_store = CastStore::new(cx);
        let settings = handle.settings();
        let subscriptions = cx.new(|cx| {
            CommonSubscriptions::start(
                CommonSources::new(handle.as_ref(), settings.as_ref()),
                buffered_feed,
                config_store,
                sync_status_store,
                sync_activity_store,
                outbox_store,
                download_store,
                playback_store.clone(),
                cast_store,
                Arc::new(root.reporter.clone()),
                &unanswered,
                report.clone(),
                |operation, error| super::diagnostics::log_failure(operation, error),
                cx,
            )
        });
        let membership = cx.new(|cx| {
            let mut store = MembershipStore::new(
                handle.membership_reads(),
                &unanswered,
                Arc::new(root.reporter.clone()),
                |error| super::diagnostics::log_failure("Follow library membership", error),
                cx,
            );
            store.start(cx);
            store
        });
        let mut subsonic_read = ScreenSubscription::default();
        let subsonic_store = cx.new(|cx| {
            let report = report.clone();
            subsonic_read.start_with_context(
                settings.subscribe_subsonic(),
                &unanswered,
                cx,
                move |store: &mut SubsonicStore, answer, cx| {
                    match answer {
                        Ok(view) => store.apply(view, cx),
                        Err(error) => report("Follow Subsonic status", &error, cx),
                    }
                    Delivery::Unchanged
                },
                |_| {},
                |error| super::diagnostics::log_failure("Follow Subsonic status", &error),
            );
            SubsonicStore::default()
        });
        let profile = cx.new(|cx: &mut Context<CurrentProfile>| {
            cx.observe(&root.strings, |_, _, cx| cx.notify()).detach();
            cx.observe(&root.theme, |_, _, cx| cx.notify()).detach();
            let store = membership.read(cx);
            let (people, members_error) = (store.people().clone(), store.error().clone());
            cx.observe(&people, |_, _, cx| cx.notify()).detach();
            cx.observe(&members_error, |_, _, cx| cx.notify()).detach();
            CurrentProfile {
                strings: root.strings.clone(),
                theme: root.theme.clone(),
                people,
                members_error,
            }
        });
        let images = ImageStore::new(handle.clone(), cx.background_executor().clone());
        let library = Library::new(handle.clone(), Arc::new(root.reporter.clone()));
        let projection = cx.new(|cx| {
            let bugs = root.reporter.message_bugs();
            let initial =
                Rc::new(Strings::new(root.strings.read(cx).locales().clone(), bugs.clone()));
            cx.observe(
                &root.strings,
                move |projection: &mut LibraryProjectionStore, strings, cx| {
                    let locale = strings.read(cx).locales().clone();
                    projection.install_strings(Rc::new(Strings::new(locale, bugs.clone())), cx);
                },
            )
            .detach();
            LibraryProjectionStore::new(
                unanswered.clone(),
                initial,
                |error| super::diagnostics::log_failure("Cancel a library read", &error),
                cx,
            )
        });
        let sort_language = Rc::new(RefCell::new(Some(sort_language)));
        let casting = cx.new(|_| {
            CastStart::new(library.cast(), unanswered.clone(), move |error, cx| {
                report("Cast to a receiver", &error, cx)
            })
        });
        let folders = ImportFolderEntry::new(
            watched_folder_adder(handle.clone()),
            ui.clone(),
            root.strings.clone(),
        );
        let mut service = Self {
            library_id,
            handle,
            settings,
            library,
            images,
            device_time_zone,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            media: None,
            profile,
            playback_store,
            casting,
            subscriptions,
            zone_refresh: None,
            sort_language,
            sort_refresh: None,
            membership,
            _subsonic_store: subsonic_store,
            subsonic_read,
            file_panel_session: FilePanelSession::default(),
            ui,
            folders,
            projection,
            drag_session: DragSession::default(),
            #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
            unanswered,
        };
        service.refresh_sort_language(root.strings.clone(), root.window.window_id(), cx);
        service
    }

    pub(super) fn library_id(&self) -> &str {
        &self.library_id
    }

    /// Takes the system's media controls. A library this one replaces releases them first.
    pub(super) fn open_media(
        &mut self,
        root: &super::RootView<impl LibraryRemovalHost<Handle = H>>,
        cx: &mut App,
    ) {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            self.media = root.media.and_then(|open| {
                open(
                    &self.library,
                    self.images.clone(),
                    &self.playback_store,
                    root.strings.clone(),
                    root.window,
                    cx,
                )
            });
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = (root, cx);
    }

    /// Releases the system's media controls. The task ends once another session can take them.
    pub(super) fn release_media(&mut self, cx: &mut App) -> Option<Task<()>> {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        return self.media.take().map(|media| media.close(cx));
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = cx;
            None
        }
    }

    pub(super) fn show_error(
        &self,
        window: WindowId,
        error: &BridgeError,
        title: Option<String>,
        strings: &Entity<Strings>,
        cx: &mut App,
    ) {
        ui_store::show_error(&self.ui, strings, window, error, title, cx);
    }

    #[cfg(test)]
    pub(super) fn library(&self) -> &Library<H> {
        &self.library
    }

    #[cfg(any(test, all(debug_assertions, feature = "test-utils", target_os = "linux")))]
    pub(super) fn profile(&self) -> &Entity<CurrentProfile> {
        &self.profile
    }

    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub(super) fn unanswered_reads(&self) -> &UnansweredCount {
        &self.unanswered
    }

    pub(super) fn profile_view(&self) -> AnyElement {
        self.profile.clone().into_any_element()
    }

    pub(super) fn refresh_device_time_zone(&mut self, cx: &App) {
        let zone = self.device_time_zone.clone();
        let refresh = read_device_zone(cx.background_executor());
        self.zone_refresh = Some(cx.foreground_executor().spawn(async move {
            match refresh.await {
                Ok(next) => zone.set(Some(next)),
                Err(error) => {
                    zone.set(None);
                    super::diagnostics::log_failure("Refresh the playback time zone", &error);
                }
            }
        }));
    }

    pub(super) fn refresh_sort_language(
        &mut self,
        strings: Entity<Strings>,
        window: WindowId,
        cx: &App,
    ) {
        let tag = strings.read(cx).locales().device_language.id.to_string();
        if self.sort_language.borrow().as_ref() == Some(&tag) {
            return;
        }
        self.sort_language.replace(Some(tag.clone()));
        let current = Rc::downgrade(&self.sort_language);
        let previous = self.sort_refresh.take();
        let ui = self.ui.downgrade();
        let write = self.settings.clone().set_sort_language(tag.clone());
        self.sort_refresh = Some(cx.spawn(async move |cx| {
            if let Some(previous) = previous {
                previous.await;
            }
            if current.strong_count() == 0 {
                return;
            }
            let Err(error) = write.await else { return };
            let Some(current) = current.upgrade() else { return };
            super::diagnostics::log_failure("Apply the library sort language", &error);
            if current.borrow().as_ref() == Some(&tag) {
                current.take();
                cx.update(|cx| {
                    if let Some(ui) = ui.upgrade() {
                        ui_store::show_error(&ui, &strings, window, &error, None, cx);
                    }
                });
            }
        }));
    }

    /// Take in the folders an open request names, showing each failure in `window`.
    pub(super) fn open_targets(&self, window: WindowId, targets: Vec<OpenTarget>, cx: &mut App) {
        self.folders.open(window, targets, cx);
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

    /// Ends the pickers asked for so far, whose answers then reach nothing.
    pub(super) fn end_file_panels(&mut self) {
        self.file_panel_session = FilePanelSession::default();
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub(super) fn save_playback(&self) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        let handle = self.handle.clone();
        async move { handle.save_playback().await }
    }

    pub(super) fn close(
        mut self,
        background: BackgroundExecutor,
        progress: Option<Arc<H::Closing>>,
        cx: &mut App,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        let media = self.release_media(cx);
        drop(self.file_panel_session);
        drop(self.drag_session);
        drop(self.folders);
        drop(self.images);
        drop(self.library);
        drop(self.settings);
        drop(self.sort_language);
        drop(self.ui);
        let projection_ends = self.projection.update(cx, LibraryProjectionStore::close);
        drop(self.zone_refresh);
        self.casting.update(cx, CastStart::close);
        let common_ends = self.subscriptions.update(cx, |subscriptions, _| subscriptions.stop());
        let upcoming_ends = self.playback_store.update(cx, PlaybackStore::close_upcoming);
        let settings_ends = self
            .membership
            .update(cx, |membership, _| membership.stop())
            .into_iter()
            .chain([self.subsonic_read.stop()]);
        async move {
            if let Some(media) = media {
                media.await;
            }
            for end in settings_ends {
                end.wait().await;
            }
            if let Some(write) = self.sort_refresh {
                write.await;
            }
            for read in projection_ends.into_iter().chain(common_ends).chain(upcoming_ends) {
                read.wait().await;
            }
            close_library(self.handle, &background, progress).await
        }
    }
}

/// The command that takes a chosen folder into the library.
fn watched_folder_adder<H: LibrarySessionHandle>(
    handle: Arc<H>,
) -> impl Fn(Vec<u8>) -> ImportAnswer<()> {
    move |path| {
        let handle = handle.clone();
        Box::pin(async move { handle.add_watched_folder(path).await })
    }
}

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
impl AppService<AppHandle> {
    pub(super) fn work_counts(&self) -> (u64, u64) {
        (
            bae_gpui_bae_kit::core_work_count(self.handle.clone()),
            bae_gpui_bae_kit::undelivered_live_query_changes(self.handle.clone()),
        )
    }
}

/// Logs a failure of `operation` and shows it in `window`.
fn failure_report(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
) -> impl Fn(&'static str, &BridgeError, &mut App) + Clone + 'static {
    let ui = ui.downgrade();
    let strings = strings.clone();
    move |operation, error, cx| {
        super::diagnostics::log_failure(operation, error);
        if let Some(ui) = ui.upgrade() {
            ui_store::show_error(&ui, &strings, window, error, None, cx);
        }
    }
}

pub(super) struct CurrentProfile {
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    people: Entity<Option<BridgeMembersView>>,
    members_error: Entity<Option<BridgeError>>,
}

impl CurrentProfile {
    pub(super) fn line(&self, cx: &App) -> String {
        let strings = self.strings.read(cx);
        match self.people.read(cx) {
            Some(members) => {
                if let Some(profile) =
                    members.own.as_ref().and_then(|member| member.profile.as_ref())
                {
                    return profile.name.clone();
                }
            }
            None => {
                if let Some(error) = self.members_error.read(cx) {
                    return error
                        .localized_line(strings)
                        .expect("a members read reports a diagnostic");
                }
            }
        }
        text!(strings, Person, "No name").into_owned()
    }
}

impl Render for CurrentProfile {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let style = GpuiThemeTextStyle::BODY;
        div()
            .p(ThemeSpace::EDGE)
            .font(style.font())
            .text_size(style.size)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(self.line(cx))
    }
}
