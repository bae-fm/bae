//! The main window's parts over the open library's stores.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_page::{
    AlbumPageParts, AlbumStorageServices, EditRelease, EditedRelease, EditorOpened, RefreshCovers,
};
use bae_gpui_album_tracks::TrackSaveAs;
use bae_gpui_bae_kit::{
    diagnostics::report_bug, line_clock::line_now_ms, BridgeError, BugReporter,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls, Playback};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_components::{EditingCommitCommands, OpenRecord};
use bae_gpui_import_confirmation::CoverServices;
use bae_gpui_import_preview::GpuiPreviewOverlay;
use bae_gpui_library_kit::{
    show_play_outcome, Commands, ListedTrackActions, ListedTrackRow, QueueActions,
};
use bae_gpui_library_screen::{LibraryView, LibraryViewHost, LibraryViewParts, LibraryViewStores};
use bae_gpui_now_playing::{
    CastControls, CastPinParts, GpuiNowPlayingBarContainer, GpuiPlaybackCastPin,
};
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_playback_panes::{GpuiSidePaneContainer, SidePaneParts};
use bae_gpui_playlists::{GpuiPlaylistSheets, PlaylistParts};
use bae_gpui_release_editing::{
    AlbumSearchServices, CatalogSearchParts, FindOnlineWindow, GpuiAlbumEdit, OpenLink,
    PeoplePickerServices, ReleaseCoverWrites, ReleaseEditServices, SavedReleaseEditorParts,
};
use bae_gpui_services::{
    desktop_services::DesktopServices,
    import_folder_entry::ImportFolderEntry,
    importer::Importer,
    now_playing_navigation_action::NowPlayingNavigationAction,
    settings_navigation::SettingsPage,
    ui_store,
    web_links::{open_website, OpenPage},
};
use bae_gpui_storage_cells::StorageChipParts;
use bae_gpui_storage_manager::{
    OutputFolderFile, QueuePauses, StorageActionRunner, StorageBarLook,
};
use gpui::{App, AppContext, Entity, Window};

use super::{failure_report, AppService};
use crate::{
    activity::ActivityParts,
    avatar_button::{PersonMenuHandlers, PersonParts},
    gpui_main_window::{GpuiMainWindow, MainWindowHost, MainWindowViews},
    title_bar::{GpuiTitleBar, TitleBarParts},
};

impl<H: DesktopServices + LibraryCalls + ImageCore> AppService<H> {
    /// The main window over this library, in `window`, whose app `host` is.
    pub(crate) fn main_window(
        &self,
        host: MainWindowHost,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<GpuiMainWindow<H>> {
        let window_id = window.window_handle().window_id();
        let handle = self.shared.handle().clone();
        let strings = host.strings.clone();
        let theme = host.theme.clone();
        let stack = host.presentations.clone();
        let ui = self.ui_store.clone();
        let unanswered = self.unanswered.clone();
        let library = self.library.clone();
        let images = self.images.clone();
        let playback_store = self.shared.playback_store().clone();
        let projections = self.shared.library_projection_store().clone();
        let config = self.shared.config_store().config().clone();
        let last_save_preset = self.shared.config_store().last_save_preset().clone();
        let outputs = self.outputs(cx);
        let navigation = self.settings_navigation.clone();
        let drag = self.drag_session.clone();
        let reporter = self.reporter.clone();
        let bug: Rc<dyn Fn(&str)> = {
            let reporter = reporter.clone();
            Rc::new(move |detail| report_bug(reporter.as_ref(), "Main window", detail, detail))
        };
        let report = failure_report(&ui, &strings, window_id);
        let cancel_failed: Rc<dyn Fn(BridgeError)> =
            Rc::new(|error| crate::diagnostics::log_failure("Cancel a library read", &error));
        // Each button that opens a page of Settings selects it first.
        let open_settings_on = |page: SettingsPage| -> WindowAction {
            let (navigation, open) = (navigation.clone(), host.open_settings.clone());
            Rc::new(move |window, cx| {
                navigation.update(cx, |navigation, cx| {
                    navigation.select(page);
                    cx.notify();
                });
                open(window, cx);
            })
        };

        let queue = Rc::new(QueueActions::new(
            library.clone(),
            ui.clone(),
            strings.clone(),
            playback_store.clone(),
            drag.clone(),
            unanswered.clone(),
        ));
        let save_as = TrackSaveAs {
            export: handle.export(),
            outputs: outputs.clone(),
            last_save_preset: last_save_preset.clone(),
            open_formats: open_settings_on(SettingsPage::SaveAs),
            choose_file: host.choose_file.clone(),
            stack: stack.clone(),
            theme: theme.clone(),
            strings: strings.clone(),
        };
        let track_actions = ListedTrackActions::new(
            library.clone(),
            ui.clone(),
            projections.clone(),
            playback_store.clone(),
            save_as,
            drag.clone(),
            unanswered.clone(),
            cancel_failed.clone(),
            cx,
        );
        let commands = || {
            Commands::new(ui.clone(), strings.clone(), playback_store.clone(), unanswered.clone())
        };
        let files = StorageActionRunner::new(
            handle.release_editor(),
            library.sync(),
            library.downloads(),
            outputs.clone(),
            config.clone(),
            last_save_preset,
            OutputFolderFile::new(&self.preferences),
            host.choose_folder.clone(),
            navigation.clone(),
            host.open_settings.clone(),
            stack.clone(),
            ui.clone(),
            unanswered.clone(),
            theme.clone(),
            strings.clone(),
        );
        let album_storage = {
            let chips = {
                let outbox = self.shared.outbox_store().clone();
                let downloads = self.shared.download_store().clone();
                let (strings, theme) = (strings.clone(), theme.clone());
                move || StorageChipParts {
                    outbox: outbox.clone(),
                    downloads: downloads.clone(),
                    strings: strings.clone(),
                    theme: theme.clone(),
                }
            };
            let (handle, stack) = (handle.clone(), stack.clone());
            let (unanswered, cancel_failed) = (unanswered.clone(), cancel_failed.clone());
            Rc::new(move || {
                AlbumStorageServices::new(
                    handle.storage_reads(),
                    chips(),
                    stack.clone(),
                    unanswered.clone(),
                    cancel_failed.clone(),
                )
            })
        };
        let refresh_covers: RefreshCovers = {
            let importer = handle.importer();
            Rc::new(move |release| Box::pin(importer.clone().refresh_release_covers(release)))
        };
        let open_page: OpenPage = Rc::new(open_website);
        let open_record: OpenRecord = {
            let open_page = open_page.clone();
            let (ui, strings) = (ui.clone(), strings.clone());
            Rc::new(move |record, window, cx| {
                open_link(&open_page, record.url.clone(), &ui, &strings, window, cx)
            })
        };
        let covers = CoverServices::new(
            images.clone(),
            ui.clone(),
            strings.clone(),
            theme.clone(),
            unanswered.clone(),
            cancel_failed.clone(),
            host.text_reader.clone(),
            bug.clone(),
        );
        let pictures = PictureServices::new(
            handle.people(),
            images.clone(),
            ui.clone(),
            strings.clone(),
            theme.clone(),
            reporter.clone(),
            cancel_failed.clone(),
            unanswered.clone(),
        );
        let edit: EditRelease = {
            let editing_parts = EditorWiring {
                handle: handle.clone(),
                library: library.clone(),
                covers,
                pictures: pictures.clone(),
                config: config.clone(),
                navigation: navigation.clone(),
                open_settings: open_settings_on(SettingsPage::Import),
                open_page: open_page.clone(),
                open_record: open_record.clone(),
                stack: stack.clone(),
                cover_writes: {
                    let handle = handle.clone();
                    ReleaseCoverWrites::new(
                        move |release, selection| handle.change_cover(release, selection),
                        cx,
                    )
                },
                cancel_failed: cancel_failed.clone(),
                reporter: reporter.clone(),
            };
            Rc::new(move |release, opened, window, cx| {
                editing_parts.open(release, opened, window, cx)
            })
        };
        let album_page = Rc::new(AlbumPageParts::new(
            track_actions.clone(),
            library.clone(),
            commands(),
            unanswered.clone(),
            cancel_failed.clone(),
            files,
            album_storage,
            images.clone(),
            config.clone(),
            refresh_covers,
            open_record,
            host.text_reader.clone(),
            edit,
        ));

        let layout =
            crate::main_window_layout::MainWindowLayoutState::new(ui.read(cx).side_pane().0);
        let side_pane_motion = layout.side_pane();
        let library_view = cx.new(|cx| {
            let stores = LibraryViewStores::new(
                self.browse.clone(),
                config.clone(),
                stack.clone(),
                drag.clone(),
                unanswered.clone(),
                side_pane_motion,
            );
            let parts = LibraryViewParts::new(
                library.clone(),
                queue.clone(),
                album_page,
                projections.clone(),
                track_actions.clone(),
                pictures,
            );
            let report = report.clone();
            let view_host = LibraryViewHost::new(
                {
                    let open = open_settings_on(SettingsPage::Import);
                    move |window, cx| open(window, cx)
                },
                open_page.clone(),
                host.choose_picture.clone(),
                move |operation, error, cx| report(operation, error, cx),
                |operation, error| crate::diagnostics::log_failure(operation, error),
            );
            LibraryView::new(stores, parts, view_host, window, cx)
        });

        let playback = handle.playback();
        let now: bae_gpui_bae_kit::line_clock::LineNow = Rc::new(line_now_ms);
        let playback_bar = {
            let cast_store = self.shared.cast_store().clone();
            let cast = CastControls::new(
                handle.cast(),
                cast_store.clone(),
                self.shared.cast_start().clone(),
                stack.clone(),
                theme.clone(),
                strings.clone(),
            );
            let actions = track_actions.clone();
            let dropped_on = queue.clone();
            cx.new(|cx| {
                GpuiNowPlayingBarContainer::new(
                    playback_store.clone(),
                    config.clone(),
                    ui.clone(),
                    stack.clone(),
                    cast_store,
                    cast,
                    images.clone(),
                    playback.clone(),
                    handle.queue(),
                    unanswered.clone(),
                    reporter.clone(),
                    Rc::new(move |view, track, focus, anchor| {
                        actions.attach_menu(view, ListedTrackRow::Playing(track), focus, anchor)
                    }),
                    Rc::new(move |dropped, window, cx| {
                        dropped_on.add_dropped(&dropped, window, cx)
                    }),
                    now.clone(),
                    strings.clone(),
                    theme.clone(),
                    window,
                    cx,
                )
            })
        };
        let cast_pin = {
            let parts = CastPinParts::new(
                self.shared.cast_start().clone(),
                stack.clone(),
                theme.clone(),
                strings.clone(),
            );
            cx.new(|cx| GpuiPlaybackCastPin::new(parts, window, cx))
        };
        let playlist_sheets = cx.new(|cx| {
            GpuiPlaylistSheets::new(
                library.clone(),
                ui.clone(),
                unanswered.clone(),
                strings.clone(),
                theme.clone(),
                stack.clone(),
                window,
                cx,
            )
        });
        let preview = cx.new(|cx| {
            GpuiPreviewOverlay::new(
                &playback_store,
                handle.preview_audio(),
                strings.clone(),
                theme.clone(),
                now.clone(),
                bug.clone(),
                cx,
            )
        });

        let make_side_pane = {
            let playlists = PlaylistParts::new(
                library.clone(),
                ui.clone(),
                projections.clone(),
                track_actions.clone(),
                Rc::new(commands()),
                images.clone(),
                strings.clone(),
                theme.clone(),
                stack.clone(),
            );
            let (actions, images) = (track_actions.clone(), images.clone());
            let (playback_store, queue) = (playback_store.clone(), queue.clone());
            let (history, history_list) = (self.history.clone(), self.history_list.clone());
            let zone = self.shared.device_time_zone().clone();
            let (bug, report, ui, now) = (bug.clone(), report.clone(), ui.clone(), now.clone());
            let projections = projections.clone();
            Box::new(move |window: &mut Window, cx: &mut App| {
                let report = report.clone();
                let parts = SidePaneParts::new(
                    actions.clone(),
                    images.clone(),
                    playback_store.clone(),
                    queue.clone(),
                    projections.clone(),
                    playlists.clone(),
                    history.clone(),
                    history_list.clone(),
                    zone.clone(),
                    now.clone(),
                    bug.clone(),
                    Rc::new(|operation, error| crate::diagnostics::log_failure(operation, error)),
                    Rc::new(move |operation, error, cx| report(operation, error, cx)),
                );
                let ui = ui.clone();
                let close: WindowAction = Rc::new(move |_, cx| {
                    ui.update(cx, |ui, cx| ui.set_side_pane_presented(false, cx));
                });
                cx.new(|cx| GpuiSidePaneContainer::new(parts, close, window, cx)).into()
            })
        };

        let title_bar = {
            let pauses = {
                let report = report.clone();
                QueuePauses::new(
                    library.sync(),
                    library.downloads(),
                    outputs,
                    unanswered.clone(),
                    move |error, cx| report("Pause or resume a queue", &error, cx),
                )
            };
            let activity = ActivityParts {
                activity: self.shared.sync_activity_store().clone(),
                subsonic: self.desktop_subscriptions.read(cx).subsonic_store().clone(),
                launch: host.launch.clone(),
                library_load: host.load_error.clone(),
                read_names: host.read_names.clone(),
                stack: stack.clone(),
                navigation: navigation.clone(),
                open_settings: host.open_settings.clone(),
                open_storage_manager: host.open_storage_manager.clone(),
                look: StorageBarLook {
                    strings: strings.clone(),
                    theme: theme.clone(),
                    report_bug: bug.clone(),
                },
                time_zone: self.shared.device_time_zone().clone(),
            };
            let membership = self.shared.membership_store().read(cx);
            let person = PersonParts::new(
                membership.people().clone(),
                membership.self_is_admin().clone(),
                self.shared.sync_status_store().clone(),
                images.clone(),
                PersonMenuHandlers {
                    set_up_cloud_home: host.open_settings.clone(),
                    add_device: host.open_settings.clone(),
                    invite: host.open_settings.clone(),
                    settings: host.open_settings.clone(),
                },
            );
            GpuiTitleBar::new(
                TitleBarParts::new(
                    ui.clone(),
                    projections,
                    library.clone(),
                    host.root_focus.clone(),
                    activity,
                    pauses,
                    person,
                ),
                window,
                cx,
            )
        };

        let navigation = NowPlayingNavigationAction::new(
            playback_store.clone(),
            ui.clone(),
            strings.clone(),
            bug.clone(),
        );
        let views = MainWindowViews::new(
            ui.clone(),
            strings.clone(),
            theme,
            stack,
            title_bar,
            library_view.into(),
            playback_bar.into(),
            make_side_pane,
            preview,
            handle.preview_audio(),
            playback_store,
            self.shared.cast_start().clone(),
            playback,
            unanswered,
            ImportFolderEntry::new(handle.importer(), ui, strings),
            navigation,
            host.choose_folder.clone(),
            host.now.clone(),
            bug,
            (cast_pin, playlist_sheets),
        );
        cx.new(|cx| GpuiMainWindow::new(views, layout, window, cx))
    }
}

/// Opens the page at `url`, and shows a failure in `window`.
fn open_link(
    open_page: &OpenPage,
    url: url::Url,
    ui: &Entity<bae_gpui_services::ui_store::UiStore>,
    strings: &Entity<bae_gpui_bae_kit::strings::Strings>,
    window: &mut Window,
    cx: &mut App,
) {
    let opening = open_page(url, window, cx);
    let (ui, strings) = (ui.clone(), strings.clone());
    let window_id = window.window_handle().window_id();
    cx.spawn(async move |cx| {
        if let Err(error) = opening.await {
            cx.update(|cx| {
                let line = error.message(strings.read(cx)).into_owned();
                let shown = bae_gpui_bae_kit::bridge_words::DisplayError::new(line);
                ui.update(cx, |ui, cx| ui.show_error(window_id, shown, None, cx));
            });
        }
    })
    .detach();
}

/// What a release editor is made of, for each *Edit* of an album page.
struct EditorWiring<H: DesktopServices + LibraryCalls + ImageCore> {
    handle: Arc<H>,
    library: Rc<bae_gpui_bae_kit_services::Library<H>>,
    covers: CoverServices<H>,
    pictures: PictureServices<H::People, H>,
    config: Entity<bae_gpui_bae_kit::BridgeConfig>,
    navigation: Entity<bae_gpui_services::settings_navigation::SettingsNavigation>,
    open_settings: WindowAction,
    open_page: OpenPage,
    open_record: OpenRecord,
    cover_writes: ReleaseCoverWrites,
    cancel_failed: Rc<dyn Fn(BridgeError)>,
    stack: Entity<bae_gpui_bae_kit_views::Presentations>,
    reporter: Arc<dyn BugReporter>,
}

impl<H: DesktopServices + LibraryCalls + ImageCore> EditorWiring<H> {
    fn open(
        &self,
        release: EditedRelease,
        opened: EditorOpened,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Task<()> {
        let EditedRelease { release_id, name, album_id } = release;
        let handle = &self.handle;
        let (ui, strings, theme) =
            (self.pictures.ui(), self.pictures.strings(), self.pictures.theme());
        let images = self.pictures.images();
        let unanswered = self.pictures.unanswered().clone();
        let stack = self.stack.clone();
        let services = ReleaseEditServices::new(
            EditingCommitCommands::new(cx),
            strings.clone(),
            ui.clone(),
            unanswered.clone(),
            self.cancel_failed.clone(),
        );
        let open_link_in_window: OpenLink = {
            let (open_page, ui, strings) = (self.open_page.clone(), ui.clone(), strings.clone());
            Rc::new(move |url, window, cx| open_link(&open_page, url, &ui, &strings, window, cx))
        };
        let search = CatalogSearchParts::new(
            handle.importer(),
            handle.identify_reads(),
            self.config.clone(),
            FindOnlineWindow::new(
                images.clone(),
                strings.clone(),
                theme.clone(),
                stack.clone(),
                self.navigation.clone(),
                ui.clone(),
            ),
            self.open_settings.clone(),
            open_link_in_window,
        );
        let artist_search = {
            let library = self.library.clone();
            Rc::new(move |text| library.artist_search(text))
        };
        let people = PeoplePickerServices::new(
            self.pictures.clone(),
            images.clone(),
            unanswered.clone(),
            artist_search,
        );
        let albums = AlbumSearchServices::new(
            handle.album_search(self.reporter.clone()),
            theme.clone(),
            strings.clone(),
            unanswered.clone(),
            self.cancel_failed.clone(),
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
        let parts = SavedReleaseEditorParts::new(
            handle.release_editing(),
            services,
            search,
            stack,
            theme.clone(),
            people,
            albums,
            images.clone(),
            self.covers.clone(),
            gallery,
            self.cover_writes.clone(),
            read_document,
            self.open_record.clone(),
            play_track,
        );
        GpuiAlbumEdit::open(parts, release_id, name, album_id, opened, window, cx)
    }
}
