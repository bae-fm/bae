//! The main window's parts over the open library's stores.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_page::{AlbumPageParts, AlbumStorageServices, EditRelease, RefreshCovers};
use bae_gpui_album_tracks::TrackSaveAs;
use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    line_clock::line_millis,
    BridgeConfig, BridgeError,
};
use bae_gpui_bae_kit_services::{ImageCore, Library, LibraryCalls};
use bae_gpui_bae_kit_views::{Presentations, WindowAction};
use bae_gpui_components::{OpenRecord, OpenWebPage};
use bae_gpui_import_confirmation::CoverServices;
use bae_gpui_import_preview::GpuiPreviewOverlay;
use bae_gpui_library_kit::{Commands, ListedTrackActions, ListedTrackRow, QueueActions};
use bae_gpui_library_screen::{LibraryView, LibraryViewHost, LibraryViewParts, LibraryViewStores};
use bae_gpui_now_playing::{
    CastControls, CastPinParts, GpuiNowPlayingBarContainer, GpuiPlaybackCastPin,
};
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_playback_panes::{GpuiSidePaneContainer, SidePaneParts};
use bae_gpui_playlists::{GpuiPlaylistSheets, PlaylistParts};
use bae_gpui_release_editing::ReleaseCoverWrites;
use bae_gpui_services::{
    desktop_services::DesktopServices,
    importer::Importer,
    now_playing_navigation_action::NowPlayingNavigationAction,
    settings_navigation::{SettingsNavigation, SettingsPage},
    ui_store,
    web_links::{open_website, OpenPage},
};
use bae_gpui_storage_cells::StorageChipParts;
use bae_gpui_storage_manager::{
    OutputFolderFile, QueuePauses, StorageActionRunner, StorageBarLook,
};
use gpui::{AnyView, App, AppContext, Div, Entity, Window};

use super::{failure_report, AppService};
use crate::{
    activity::ActivityParts,
    avatar_button::PersonParts,
    gpui_main_window::{GpuiMainWindow, MainWindowHost, MainWindowViews},
    search_card::{GpuiSearchCard, SearchCardParts},
    title_bar::{GpuiTitleBar, TitleBarParts},
};

mod editor_wiring;
mod person_menu;

pub(crate) use editor_wiring::ImportSection;

/// The library's main window as the app's root draws it: the window's view, and the keys of its
/// menu bar, which the window's root answers.
pub(crate) struct DrawnMainWindow {
    pub(crate) view: AnyView,
    pub(crate) menu_keys: MenuKeys,
}

/// Adds the menu bar's key handlers to the element at the window's root.
type MenuKeys = Box<dyn Fn(Div, &Window) -> Div>;

/// The parts of one window's release editors, which the window makes once.
struct EditorWiring<H: DesktopServices + LibraryCalls + ImageCore> {
    handle: Arc<H>,
    library: Rc<Library<H>>,
    covers: CoverServices<H>,
    pictures: PictureServices<H::People, H>,
    config: Entity<BridgeConfig>,
    navigation: Entity<SettingsNavigation>,
    open_web_page: OpenWebPage,
    open_record: OpenRecord,
    cover_writes: ReleaseCoverWrites,
    cancel_failed: Rc<dyn Fn(BridgeError)>,
    stack: Entity<Presentations>,
    reporter: BugReports,
}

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
        let bug: Rc<dyn Fn(AppBug)> = {
            let reporter = reporter.clone();
            Rc::new(move |detail| reporter.report("Main window", detail))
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
        let open_web_page: OpenWebPage = {
            let open_page = open_page.clone();
            let (ui, strings) = (ui.clone(), strings.clone());
            Rc::new(move |url, window, cx| open_link(&open_page, url, &ui, &strings, window, cx))
        };
        let open_record: OpenRecord = {
            let open = open_web_page.clone();
            Rc::new(move |record, window, cx| open(record.url.clone(), window, cx))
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
            open_web_page.clone(),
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
        let editor = Rc::new(EditorWiring {
            handle: handle.clone(),
            library: library.clone(),
            covers,
            pictures: pictures.clone(),
            config: config.clone(),
            navigation: navigation.clone(),
            open_web_page: open_web_page.clone(),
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
        });
        let import = editor.import_section(self, &host, window, cx);
        let edit: EditRelease = {
            let editor = editor.clone();
            let open_settings = open_settings_on(SettingsPage::Import);
            Rc::new(move |release, opened, window, cx| {
                editor.open(release, open_settings.clone(), opened, window, cx)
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
            open_web_page,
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
        let now: bae_gpui_bae_kit::line_clock::LineNow = {
            let now = host.now.clone();
            Rc::new(move || line_millis(now()))
        };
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
                self.person_menu(&host, window),
            );
            GpuiTitleBar::new(
                TitleBarParts::new(
                    ui.clone(),
                    projections.clone(),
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

        let search = {
            let parts = SearchCardParts::new(
                projections,
                track_actions.clone(),
                images.clone(),
                title_bar.search_field().clone(),
                title_bar.search_place(),
                host.root_focus.clone(),
            );
            cx.new(|cx| GpuiSearchCard::new(parts, window, cx))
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
            search,
            library_view.into(),
            playback_bar.into(),
            make_side_pane,
            preview,
            handle.preview_audio(),
            playback_store,
            self.shared.cast_start().clone(),
            playback,
            unanswered,
            self.import_folder_entry.clone(),
            navigation,
            host.choose_folder.clone(),
            host.now.clone(),
            bug,
            (cast_pin, playlist_sheets),
            import,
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
            cx.update(|cx| ui_store::show_link_failure(&ui, &strings, window_id, error, cx));
        }
    })
    .detach();
}
