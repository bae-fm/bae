//! The grid, the album page and playback over the real core and a library of six albums.

use std::{
    cell::{Cell, OnceCell},
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

use bae_gpui_album_grid::{AlbumGridHost, GpuiAlbumGrid};
use bae_gpui_album_page::{AlbumPageParts, GpuiAlbumPanelContainer};
use bae_gpui_album_tracks::TrackSaveAs;
use bae_gpui_app_host::settings_directory;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports, test_waits::arrived, AppHandle, BridgeCancellation, BridgeError,
    BridgeSaveBitDepth, BridgeSaveCodec, BridgeSavePreset, BridgeTransfers, LibraryHome,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    AppHandleDownloads, AppHandleSync, ImageStore, Library, LibraryHost, LibraryProjectionStore,
    LibrarySessionHandle, PlaybackStore,
};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_bae_kit_views::focus;
use bae_gpui_fake_core::{fake_config, FakePictureText};
use bae_gpui_fixtures::RealLibraryFixture;
use bae_gpui_grid_test_support::grid_window::{
    open_grid, GridReads, GridWindowParts, OpeningGrid, HEIGHT, WIDTH,
};
use bae_gpui_library_kit::{Commands, ListedTrackActions};
use bae_gpui_services::{
    desktop_services::DesktopServices,
    drag_payload::DragSession,
    outputs::{AppHandleOutputs, Outputs},
    settings_navigation::SettingsNavigation,
};
use bae_gpui_storage_manager::{OutputFolderFile, StorageActionRunner};
use bae_gpui_test_support::{panicking_bug_reports, test_strings::english};
use gpui::{px, size, App, AppContext, EmptyView, Entity, Modifiers, TestAppContext};

use super::{close_window, open_app, painted, report_step, shown, watch};

/// The real library of six albums, open.
struct OpenLibrary {
    /// Keeps the library's folder while it is open, and prints its log when a test fails.
    _fixture: RealLibraryFixture,
    handle: Arc<AppHandle>,
}

impl OpenLibrary {
    async fn six_albums(cx: &mut TestAppContext) -> Self {
        // The real core answers from its own threads.
        cx.executor().allow_parking();
        let fixture =
            arrived(&cx.executor(), "the fixture library", RealLibraryFixture::six_albums()).await;
        let fixture = fixture.expect("prepare the real library");
        let host = fixture.host.clone();
        let loading = host.clone().loading();
        let cancellation = BridgeCancellation::new();
        let handle = host.open_library(fixture.library_id.clone(), false, loading, cancellation);
        let opened = arrived(&cx.executor(), "the open library", handle)
            .await
            .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log()));
        Self { _fixture: fixture, handle: opened.library }
    }

    /// What the grid reads from the library.
    fn reads(
        &self,
        unanswered: &UnansweredCount,
        cx: &mut TestAppContext,
    ) -> GridReads<AppHandle, AppHandle> {
        let library = Library::new(self.handle.clone(), panicking_bug_reports());
        GridReads {
            library: Rc::new(library),
            images: ImageStore::new(self.handle.clone(), cx.executor()),
            unanswered: unanswered.clone(),
            grouped: Rc::new(Cell::new(false)),
        }
    }

    fn close(self) {
        LibrarySessionHandle::close_library(self.handle.as_ref(), None)
            .expect("the library closes");
    }
}

/// What the album page over the real library is made of, besides the grid's window.
struct SmokePage {
    handle: Arc<AppHandle>,
    preferences: PathBuf,
    unanswered: UnansweredCount,
    images: ImageStore<AppHandle>,
}

impl SmokePage {
    /// The grid's callbacks, whose open album shows the album page.
    fn host(self, window: GridWindowParts) -> AlbumGridHost {
        let parts = OnceCell::new();
        AlbumGridHost::new(
            |_, _, _| panic!("no card's menu is chosen from"),
            move |album, rows, detail_window, cx| {
                let parts = parts.get_or_init(|| Rc::new(self.page_parts(&window, cx)));
                let album = album.to_owned();
                cx.new(|cx| {
                    let parts = parts.clone();
                    GpuiAlbumPanelContainer::new(parts, album, rows, detail_window, cx)
                })
            },
            |error| panic!("{error}"),
        )
    }

    fn page_parts(&self, window: &GridWindowParts, cx: &mut App) -> SmokeParts {
        let GridWindowParts { ui, alert: _, stack, theme, strings } = window;
        let handle = &self.handle;
        let unanswered = self.unanswered.clone();
        let fail = |error: BridgeError| panic!("{error}");
        let library = Rc::new(Library::new(
            handle.clone(),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
        ));
        let projections = cx.new(|cx| {
            let bugs = panicking_bug_reports();
            LibraryProjectionStore::new(unanswered.clone(), Rc::new(english()), bugs, fail, cx)
        });
        let (buffered, _feed) = LatestStream::track_buffered(
            handle.feed_track_buffered(),
            |error, _| panic!("{error}"),
            cx,
        );
        let playback = cx.new(|cx| PlaybackStore::new(buffered, unanswered.clone(), fail, cx));
        let outputs = handle.outputs();
        let format = BridgeSavePreset {
            id: "flac".into(),
            name: "FLAC".into(),
            codec: BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::SameAsSource },
        };
        let last_save_preset = cx.new(|_| format);
        let save_as = TrackSaveAs {
            export: handle.export(),
            outputs: cx.new(|_| Outputs::new(outputs.clone(), panicking_bug_reports())),
            last_save_preset: last_save_preset.clone(),
            open_formats: Rc::new(|_, _| panic!("no sheet opens Settings")),
            formats_failed: Rc::new(|error, _| panic!("{error:?}")),
            choose_file: Rc::new(|_, _, _, _, _| panic!("no track is saved")),
            stack: stack.clone(),
            theme: theme.clone(),
            strings: strings.clone(),
        };
        let actions = ListedTrackActions::new(
            library.clone(),
            ui.clone(),
            projections,
            playback.clone(),
            save_as,
            LatestStream::default(),
            Rc::new(DragSession::default()),
            unanswered.clone(),
            Rc::new(fail),
            cx,
        );
        let commands = Commands::new(ui.clone(), strings.clone(), playback, unanswered.clone());
        let home = cx.new(|_| LibraryHome::Cloud);
        let config = cx.new(|_| fake_config("smoke"));
        let files = StorageActionRunner::new(
            handle.release_editor(),
            LibrarySessionHandle::sync(handle.as_ref()),
            handle.downloads(),
            cx.new(|_| Outputs::new(outputs, panicking_bug_reports())),
            home.clone(),
            config.clone(),
            last_save_preset,
            OutputFolderFile::new(&self.preferences),
            Rc::new(|_, _, _, _| panic!("no folder is chosen")),
            Rc::new(|_, _, _| panic!("no file is shown")),
            cx.new(|_| SettingsNavigation::default()),
            Rc::new(|_, _| panic!("no sheet opens Settings")),
            stack.clone(),
            ui.clone(),
            unanswered.clone(),
            theme.clone(),
            strings.clone(),
        );
        AlbumPageParts::new(
            actions,
            library,
            commands,
            unanswered,
            Rc::new(fail),
            files,
            Rc::new(|| panic!("no Storage sheet opens")),
            self.images.clone(),
            home,
            config,
            Rc::new(|_| panic!("no pictures open")),
            Rc::new(|_, _, _| panic!("no web page opens")),
            Arc::new(FakePictureText::default()),
            Rc::new(|_, _, _, _| panic!("no release is edited")),
        )
    }
}

type SmokeParts = AlbumPageParts<
    AppHandle,
    AppHandleOutputs,
    BridgeTransfers,
    BridgeTransfers,
    AppHandleSync,
    AppHandleDownloads,
    AppHandle,
>;

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test keeps its sort preferences in its own temporary folder"
)]
async fn the_grid_shows_the_librarys_albums(cx: &mut TestAppContext) {
    let library = OpenLibrary::six_albums(cx).await;
    let preferences = tempfile::tempdir().unwrap();
    let unanswered = UnansweredCount::default();
    let reads = library.reads(&unanswered, cx);
    let (changed, changes) = async_channel::unbounded();
    let _grid = watch::<GpuiAlbumGrid<AppHandle>>(cx, &changed);
    let OpeningGrid { slot, window, .. } = cx.update(|cx| {
        // The resize below changes the columns, which would move the cards.
        cx.set_reduce_motion(true);
        open_grid(
            reads,
            preferences.path(),
            |_| {
                AlbumGridHost::new(
                    |_, _, _| panic!("no card's menu is chosen from"),
                    |_, _, _, _| -> Entity<EmptyView> { panic!("no album opens") },
                    |error| panic!("{error}"),
                )
            },
            cx,
        )
    });
    let window = arrived(&cx.executor(), "the grid's window", window).await.unwrap();
    let mut window = HarnessWindow::new(window.into(), cx);
    window.resize(size(px(WIDTH), px(HEIGHT)));
    window.activate_accessibility();

    shown(cx, "the cards of the library's albums", &mut window, &changes, |window| {
        let tree = window.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        ["Album 05", "Album 04"]
            .iter()
            .all(|title| nodes.values().any(|node| node["aria"]["label"] == *title))
    })
    .await;

    window.visual.update(|window, _| window.remove_window());
    cx.run_until_parked();
    drop(slot);
    library.close();
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test keeps its preferences in its own temporary folder"
)]
async fn a_rating_shows_on_the_page(cx: &mut TestAppContext) {
    let library = OpenLibrary::six_albums(cx).await;
    let preferences = tempfile::tempdir().unwrap();
    let unanswered = UnansweredCount::default();
    let reads = library.reads(&unanswered, cx);
    let images = reads.images.clone();
    let parts = SmokePage {
        handle: library.handle.clone(),
        preferences: preferences.path().to_owned(),
        unanswered: unanswered.clone(),
        images,
    };
    // The grid follows the albums' list and the page of the open album.
    let (changed, changes) = async_channel::unbounded();
    let _grid = watch::<GpuiAlbumGrid<AppHandle>>(cx, &changed);
    let OpeningGrid { slot, window, .. } = cx.update(|cx| {
        cx.set_reduce_motion(true);
        focus::bind_keys(cx);
        open_grid(reads, preferences.path(), move |window| parts.host(window), cx)
    });
    let window = arrived(&cx.executor(), "the grid's window", window).await.unwrap();
    let mut window = HarnessWindow::new(window.into(), cx);
    window.resize(size(px(WIDTH), px(HEIGHT)));
    window.scale(1.);
    window.visual.update(|window, _| window.activate_window());
    shown(cx, "the album's card", &mut window, &changes, |window| {
        painted(window, "Album 05").is_some()
    })
    .await;

    let title = painted(&mut window, "Album 05").expect("the grid paints the album's card");
    window.visual.simulate_click(title.center(), Modifiers::none());
    shown(cx, "the album's page", &mut window, &changes, |window| {
        window.visual.debug_bounds("album-header-options").is_some()
    })
    .await;
    window.click("album-header-options");
    cx.run_until_parked();
    // Shuffle, Play next, Add to queue, then Rate, whose submenu starts on five stars.
    for key in ["down", "down", "down", "down", "right", "down", "enter"] {
        window.shortcut(key);
        cx.run_until_parked();
    }
    shown(cx, "the new rating on the page", &mut window, &changes, |window| {
        window.painted_elements().iter().any(|(_, label, _)| label == "4 of 5 stars")
    })
    .await;

    window.visual.update(|window, _| window.remove_window());
    cx.run_until_parked();
    drop(slot);
    library.close();
}

#[gpui::test]
async fn play_starts_the_playing_track(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    report_step("Prepare the fixture");
    let fixture =
        arrived(&cx.executor(), "the fixture library", RealLibraryFixture::six_albums()).await;
    let fixture = fixture.expect("prepare the real library");
    // The grid follows the albums' list and the page of the open album. What plays arrives from
    // core's playback thread, and changes an entity of the playback store alone.
    let (changed, changes) = async_channel::unbounded();
    let _grid = watch::<GpuiAlbumGrid<AppHandle>>(cx, &changed);
    let _playback = cx.update(|cx| {
        cx.observe_new::<PlaybackStore>(move |store, _, cx| {
            let changed = changed.clone();
            cx.observe(store.now_playing(), move |_, _, _| {
                changed.try_send(()).expect("the test receives playback's changes");
            })
            .detach();
            cx.observe(store.failure(), |_, failure, cx| {
                if let Some(failure) = failure.read(cx) {
                    panic!("playback failed: {failure:?}");
                }
            })
            .detach();
        })
    });
    report_step("Open the window");
    let settings = settings_directory();
    let window = open_app(cx, fixture.host.clone(), settings.path())
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log()));
    let mut library = HarnessWindow::new(window.into(), cx);
    shown(cx, "the album's card", &mut library, &changes, |library| {
        painted(library, "Album 05").is_some()
    })
    .await;
    let card = painted(&mut library, "Album 05").expect("the grid paints the album's card");

    report_step("Play the album from its page");
    library.visual.simulate_click(card.center(), Modifiers::none());
    shown(cx, "the album page's Play button", &mut library, &changes, |library| {
        library.visual.debug_bounds("album-header-play").is_some()
    })
    .await;
    library.click("album-header-play");
    report_step("Wait for the playing track in the bar");
    shown(cx, "the playing track in the bar", &mut library, &changes, |library| {
        let mut painted = library.painted_elements().into_iter();
        painted.any(|(_, said, _)| said == "Now playing, Album 05 Track 1 by Artist")
    })
    .await;

    close_window(cx, window).await;
}
