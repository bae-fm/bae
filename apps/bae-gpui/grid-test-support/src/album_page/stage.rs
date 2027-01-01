//! The album grid with the album page in it, over a fake library whose page reads answer when
//! a test hands a page on.

use std::{
    cell::{OnceCell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

use bae_gpui_album_grid::AlbumGridHost;
use bae_gpui_album_page::{
    AlbumPageParts, AlbumStorageServices, EditRelease, EditedRelease, GpuiAlbumPanelContainer,
    RefreshCovers,
};
use bae_gpui_app_host::{
    release_details_fixtures::details,
    storage_action_stage::{self, OpenPanels, RunnerParts},
    storage_fixtures::first_files_request,
    track_actions::TrackActionsFixture,
};
use bae_gpui_bae_kit::{
    BridgeAlbum, BridgeAlbumDetailRequest, BridgeAlbumHead, BridgeAlbumRating,
    BridgeAlbumReleaseChoices, BridgeAlbumTrackList, BridgeCreditLine, BridgeCreditedName,
    BridgeDurationClock, BridgeError, BridgeFile, BridgePersonLink, BridgeReleaseChoice,
    BridgeReleaseName, BridgeReleasePlayability, BridgeReleaseStorageBand, BridgeSavePreset,
    BridgeTrack, BridgeTrackGroup, BridgeTrackRating, LibraryHome,
};
use bae_gpui_bae_kit_services::{KeyedDetailDelivery, LibrarySessionHandle};
use bae_gpui_bae_kit_store::{AlbumDetail, DownloadStore, OutboxStore, ReleaseDetail};
use bae_gpui_components::OpenWebPage;
use bae_gpui_fake_core::{
    fake_album_page, fake_config, FakeAlbumCommands, FakeAnswers, FakeAppHandle,
    FakeAppHandleDownloads, FakeAppHandleSync, FakeImages, FakeLibrary, FakeOutputs,
    FakePictureText, FakeReleaseEditor, FakeStorage,
};
use bae_gpui_library_kit::Commands;
use bae_gpui_services::{
    app_error_alert::{AppAlert, AppErrorAlert},
    file_panels::PathAnswer,
    settings_navigation::SettingsNavigation,
};
use bae_gpui_storage_cells::StorageChipParts;
use bae_gpui_work_budgets::{
    album_options_open, album_page_in_grid, album_page_press, album_page_sheet, WorkBudget,
};
use gpui::{App, AppContext, Entity, Task};
use tempfile::TempDir;

use crate::{
    grid_fixture::{Albums, GridFixture, HostedLibrary},
    grid_window::GridWindowParts,
};

pub(crate) type Parts = AlbumPageParts<
    FakeAppHandle,
    FakeOutputs,
    FakeAlbumCommands,
    FakeReleaseEditor,
    FakeAppHandleSync,
    FakeAppHandleDownloads,
    FakeImages,
>;

/// The window's size, in which a card's row and the page under it show together.
const WINDOW_WIDTH: f32 = 1100.;
pub(super) const WINDOW_HEIGHT: f32 = 1400.;

/// The panels for a track's file that wait for an answer, each with the name it offers.
pub(crate) type SavePanels = Rc<RefCell<Vec<(String, PathAnswer)>>>;

/// The track `number` of disc `disc` of album `album`.
fn track(album: usize, disc: usize, number: usize) -> BridgeTrack {
    BridgeTrack {
        id: format!("track-{album}-{disc}-{number}"),
        title: format!("Album {album} Track {disc}-{number:02}"),
        duration_clock: BridgeDurationClock {
            negative: false,
            hours: None,
            minutes: 3,
            seconds: 0,
        },
        display_artist: None,
        position_text: number.to_string(),
        rating: BridgeTrackRating::Hidden,
        current: None,
    }
}

/// The tracks of `discs` discs of album `album`, `count` on each, split into columns as core
/// splits them.
pub(crate) fn tracks(album: usize, discs: usize, count: usize) -> BridgeAlbumTrackList {
    let group = |disc: usize| BridgeTrackGroup {
        heading: None,
        tracks: (1..=count).map(|number| track(album, disc, number)).collect(),
        total_duration: None,
        second_column_start: (count > 8).then(|| count.div_ceil(2) as u32),
    };
    BridgeAlbumTrackList { track_groups: (1..=discs).map(group).collect(), revealed_place: None }
}

/// Gives the first release of album `number` its Details, which credit a person whose page is
/// the album's artist's.
pub(crate) fn detailed(number: usize) -> impl FnOnce(&mut FakeLibrary) {
    move |library| {
        let mut answers = FakeAnswers::default();
        let mut release = details(&format!("Album {number}"), "Juno Vale");
        release.album_id = format!("album-{number}");
        answers.set(format!("release-{number}"), vec![Ok(Some(release))]);
        library.albums.details = Arc::new(answers);
    }
}

/// Has the fake owe `page` as the answers of the reads of the album of `request`.
pub(crate) fn owe_album_page(
    handle: &FakeAppHandle,
    request: &BridgeAlbumDetailRequest,
    page: &AlbumDetail,
) {
    let reads = handle.album_page_reads();
    reads.answer_head(request.album_id.clone(), Some(page.head.clone()));
    reads.answer_release(request.clone(), Some(page.release.clone()));
    reads.answer_choices_and_tracks(request, Some(page));
}

/// What core's reads answer for the page of album `number` showing `shown`, one of its
/// `releases`, the first of which is primary. The release has four tracks.
pub(crate) fn page(number: usize, releases: &[&str], shown: &str) -> AlbumDetail {
    let fake = fake_album_page(&format!("album-{number}"), shown);
    let name = |release: &str| BridgeReleaseName::Named { name: format!("Edition {release}") };
    let artist = BridgeCreditedName {
        name: "Mara Quill".into(),
        join: None,
        link: Some(BridgePersonLink::Artist { id: "artist".into() }),
    };
    AlbumDetail {
        head: BridgeAlbumHead {
            album: BridgeAlbum {
                title: format!("Album {number}"),
                year: Some(1990),
                artist_line: BridgeCreditLine { names: vec![artist] },
                primary_release_id: releases[0].into(),
                ..fake.head.album
            },
            rating: BridgeAlbumRating::Hidden,
        },
        choices: BridgeAlbumReleaseChoices {
            releases: releases
                .iter()
                .map(|release| BridgeReleaseChoice {
                    id: (*release).into(),
                    name: name(release),
                    holds_current_track: false,
                })
                .collect(),
            shown_release_index: releases
                .iter()
                .position(|release| *release == shown)
                .expect("the page shows one of its releases")
                as u32,
            shown_release_can_become_primary: shown != releases[0],
            shows_release_choices: releases.len() > 1,
        },
        release: ReleaseDetail {
            name: name(shown),
            playability: BridgeReleasePlayability::Playable,
            ..fake.release
        },
        track_list: tracks(number, 1, 4),
    }
}

/// What the page asks of the window around it, as the test's window records it.
#[derive(Clone)]
pub(crate) struct Wiring {
    pub(crate) asked: Rc<RefCell<Vec<String>>>,
    pub(crate) panels: OpenPanels,
    pub(crate) saves: SavePanels,
    pub(crate) preset: Rc<RefCell<Option<BridgeSavePreset>>>,
    /// Where the output folder is kept.
    pub(crate) preferences: PathBuf,
}

/// Says that Edit's opening of the release editor was dropped.
struct Dropped(Rc<RefCell<Vec<String>>>);

impl Drop for Dropped {
    fn drop(&mut self) {
        self.0.borrow_mut().push("edit dropped".into());
    }
}

pub(crate) fn page_parts(
    hosted: &HostedLibrary,
    window: &GridWindowParts,
    storage: &FakeStorage,
    wiring: &Wiring,
    cx: &mut App,
) -> Parts {
    let GridWindowParts { ui, alert, stack, theme, strings: _ } = window;
    let unanswered = hosted.unanswered.clone();
    let saves = wiring.saves.clone();
    let preset = wiring.preset.borrow().clone().expect("the library has a save format");
    let track_actions = TrackActionsFixture::over(
        ui.clone(),
        alert.clone(),
        unanswered.clone(),
        hosted.handle.clone(),
        preset,
        Rc::new(move |_, name, answer, _, _| {
            saves.borrow_mut().push((name, answer));
            Some(Ok(()))
        }),
        stack.clone(),
        theme.clone(),
        cx,
    );
    let strings = track_actions.strings.clone();
    let commands = Commands::new(
        ui.clone(),
        strings.clone(),
        track_actions.playback_store.clone(),
        unanswered.clone(),
    );
    let home = cx.new(|_| LibraryHome::Cloud);
    let config = cx.new(|_| fake_config("album-page"));
    let files = storage_action_stage::runner(
        RunnerParts {
            release_editor: Arc::new(FakeReleaseEditor::new(hosted.core.line.clone())),
            handle: hosted.handle.clone(),
            home: home.clone(),
            config: config.clone(),
            preferences: &wiring.preferences,
            choose_folder: storage_action_stage::panels_into(&wiring.panels),
            show_in_file_manager: Rc::new(|_, _, _| panic!("no sheet shows a file")),
            settings: cx.new(|_| SettingsNavigation::default()),
            open_settings: Rc::new(|_, _| panic!("no sheet opens Settings")),
            stack: stack.clone(),
            ui: ui.clone(),
            unanswered: unanswered.clone(),
            theme: theme.clone(),
            strings: strings.clone(),
        },
        cx,
    );
    let services = {
        let outbox = cx.new(|_| OutboxStore::new(false));
        let downloads = cx.new(|_| DownloadStore::default());
        let (storage, stack, theme) = (storage.clone(), stack.clone(), theme.clone());
        let (home, unanswered) = (home.clone(), unanswered.clone());
        Rc::new(move || {
            let chips = StorageChipParts {
                outbox: outbox.clone(),
                downloads: downloads.clone(),
                home: home.clone(),
                strings: strings.clone(),
                theme: theme.clone(),
            };
            let on_cancel_error = Rc::new(|error| panic!("{error}"));
            AlbumStorageServices::new(
                storage.reads(),
                chips,
                stack.clone(),
                unanswered.clone(),
                on_cancel_error,
            )
        })
    };
    let refresh_covers: RefreshCovers = {
        let line = hosted.core.line.clone();
        Rc::new(move |release| {
            let line = line.clone();
            Box::pin(async move { line.call("refresh_release_covers", &release, || Ok(())).await })
        })
    };
    let open_web_page: OpenWebPage = {
        let asked = wiring.asked.clone();
        Rc::new(move |url, _, _| asked.borrow_mut().push(format!("open {url}")))
    };
    let edit: EditRelease = {
        let asked = wiring.asked.clone();
        Rc::new(move |release: EditedRelease, _, _, cx: &mut App| -> Task<()> {
            let EditedRelease { release_id, title, album_id } = release;
            asked.borrow_mut().push(format!("edit {release_id} {title} {album_id}"));
            let dropped = Dropped(asked.clone());
            cx.spawn(async move |_| {
                let _dropped = dropped;
                std::future::pending::<()>().await
            })
        })
    };
    AlbumPageParts::new(
        track_actions.actions.clone(),
        track_actions.library.clone(),
        commands,
        unanswered,
        Rc::new(|error| panic!("{error}")),
        files,
        services,
        hosted.images.clone(),
        home,
        config,
        refresh_covers,
        open_web_page,
        Arc::new(FakePictureText::default()),
        edit,
    )
}

/// What the grid's window makes that the test reads and answers.
type Made = (Arc<FakeAppHandle>, FakeStorage, FakeImages, Entity<AppErrorAlert>);

/// The library's grid, whose open album shows the album page.
pub(super) struct PageStage {
    pub(super) grid: GridFixture,
    handle: Arc<FakeAppHandle>,
    /// What the page asked of the window around it, in order.
    pub(super) asked: Rc<RefCell<Vec<String>>>,
    /// The folder panels that wait for an answer.
    pub(super) panels: OpenPanels,
    pub(super) saves: SavePanels,
    /// Answers the Storage sheet's reads.
    pub(super) storage: FakeStorage,
    /// Answers the reads of covers and pictures.
    pub(super) pictures: FakeImages,
    preferences: TempDir,
    /// The errors the app's alert is to show.
    alert: Entity<AppErrorAlert>,
}

impl PageStage {
    /// The grid of `albums`, over a fake library that `script` sets up further.
    #[expect(
        clippy::disallowed_methods,
        reason = "the test keeps the output folder in its own temporary folder"
    )]
    pub(super) async fn open(albums: Albums, script: impl FnOnce(&mut FakeLibrary)) -> Self {
        let preferences = tempfile::tempdir().unwrap();
        let wiring = Wiring {
            asked: Rc::default(),
            panels: Rc::default(),
            saves: Rc::default(),
            preset: Rc::default(),
            preferences: preferences.path().to_owned(),
        };
        let preset = wiring.preset.clone();
        let script = move |library: &mut FakeLibrary| {
            storage_action_stage::seed_formats(library);
            let saving = &library.seed.as_ref().expect("the library opens").saving;
            preset.borrow_mut().replace(saving.last_save_preset.clone());
            library.play = Some(Ok(bae_gpui_bae_kit::BridgePlayOutcome::Playing));
            library.queue_add = Some(Ok(std::num::NonZeroU32::new(4)));
            library.album_writes.write = Some(Ok(()));
            script(library);
        };
        let made: Rc<RefCell<Option<Made>>> = Rc::default();
        let (keep, page_wiring) = (made.clone(), wiring.clone());
        let host = move |hosted: HostedLibrary, window: GridWindowParts| {
            let storage = FakeStorage::new(hosted.core.line.clone());
            let pictures = hosted.pictures.clone();
            let alert = window.alert.clone();
            keep.borrow_mut().replace((hosted.handle.clone(), storage.clone(), pictures, alert));
            let parts = OnceCell::new();
            AlbumGridHost::new(
                |_, _, _| panic!("no card's menu is chosen from"),
                move |album, rows, detail_window, cx| {
                    let parts = parts.get_or_init(|| {
                        Rc::new(page_parts(&hosted, &window, &storage, &page_wiring, cx))
                    });
                    let album = album.to_owned();
                    cx.new(|cx| {
                        let parts = parts.clone();
                        GpuiAlbumPanelContainer::new(parts, album, rows, detail_window, cx)
                    })
                },
                |error| panic!("{error}"),
            )
        };
        let mut grid = GridFixture::open_hosting(albums, Vec::new(), script, host).await;
        grid.resize(WINDOW_WIDTH, WINDOW_HEIGHT);
        let (handle, storage, pictures, alert) =
            made.borrow_mut().take().expect("the grid's window opened");
        let Wiring { asked, panels, saves, .. } = wiring;
        Self { grid, handle, asked, panels, saves, storage, pictures, preferences, alert }
    }

    /// Click the card of album `number`, and answer its page's reads with `page`.
    pub(super) fn open_page(&mut self, number: usize, page: &AlbumDetail) {
        let card = self.grid.card_ids[number - 1];
        self.grid.window.click(card);
        self.answer_page(page);
    }

    /// Answer the reads of the album with id `album` with `page`, whether or not the window
    /// shows that album.
    pub(super) fn answer_album(&mut self, request: BridgeAlbumDetailRequest, page: &AlbumDetail) {
        self.owe_album(request, page);
        self.grid.answer_before_any_frame();
    }

    /// Have the fake owe `page` as the answers of the reads of the album of `request`.
    pub(super) fn owe_album(&self, request: BridgeAlbumDetailRequest, page: &AlbumDetail) {
        owe_album_page(&self.handle, &request, page);
    }

    /// Answer the reads of the open album's page with `page`, but fail the read of its release
    /// with `error`.
    pub(super) fn fail_page(&mut self, page: &AlbumDetail, error: BridgeError) {
        self.grid.answer_before_any_frame();
        let request = self.request();
        let reads = self.handle.album_page_reads();
        reads.answer_head(request.album_id.clone(), Some(page.head.clone()));
        reads.answer_release_failure(error);
        reads.answer_choices_and_tracks(&request, Some(page));
        self.grid.settle();
    }

    /// Have the live read of the open album's release fail with `error`.
    pub(super) fn fail_release_read(&mut self, error: BridgeError) {
        self.handle.album_page_reads().answer_release_failure(error);
        self.grid.settle();
    }

    /// Have the live read of the open album's release answer with the release of `page`.
    pub(super) fn answer_release_read(&mut self, page: &AlbumDetail) {
        let release = Some(page.release.clone());
        self.handle.album_page_reads().answer_release(self.request(), release);
        self.grid.settle();
    }

    /// Have the next save of a heart give the open album's head read the head of `page`, as
    /// core's save does before it returns.
    pub(super) fn save_hearts_as(&mut self, page: &AlbumDetail) {
        let reads = self.handle.album_page_reads();
        let album = self.request().album_id;
        let head = page.head.clone();
        self.grid
            .line
            .change_on_next_write("set_hearted", move || reads.answer_head(album, Some(head)));
    }

    /// What the window asks core to show on the open album's page.
    pub(super) fn request(&self) -> BridgeAlbumDetailRequest {
        let ui = self.grid.ui.clone();
        self.grid.read(|cx| ui.read(cx).album_request()).expect("an album's page is open")
    }

    /// Answer the reads of the open album's page with `page`, one answer at a time.
    pub(super) fn answer_page(&mut self, page: &AlbumDetail) {
        self.grid.answer_before_any_frame();
        self.answer_album(self.request(), page);
        self.grid.settle();
    }

    /// Reveal the track `track` of `album`, as Go to Now Playing does, and answer the reads it
    /// starts with `page`.
    pub(super) fn reveal_track(&mut self, album: &str, track: &str, page: &AlbumDetail) {
        let ui = self.grid.ui.clone();
        let (album, track) = (album.to_owned(), track.to_owned());
        self.grid.window.visual.update(|_, cx| {
            ui.update(cx, |ui, cx| ui.navigate_to_album(album, Some(track), None, cx));
        });
        self.answer_page(page);
    }

    /// Run `input` and hold the work it took to `budget`.
    pub(super) fn within(&mut self, budget: WorkBudget, input: impl FnOnce(&mut Self)) {
        self.grid.work();
        input(self);
        budget.check(&self.grid.work()).unwrap();
    }

    /// Open the album's options.
    pub(super) fn open_options(&mut self) {
        self.within(album_options_open(), |stage| stage.grid.click("album-header-options"));
    }

    /// Open the album's options and click its line `line`, after which the window shows
    /// `answers` of core's answers.
    pub(super) fn choose(&mut self, line: &'static str, answers: usize) {
        self.open_options();
        self.within(album_page_in_grid("Choose a line of the album's options", answers), |stage| {
            stage.grid.click(line);
        });
    }

    /// Choose Manage storage… on the page of `release`, and answer the sheet's reads with
    /// `band` and `files`.
    pub(super) fn manage_storage(
        &mut self,
        release: &str,
        band: BridgeReleaseStorageBand,
        files: Vec<BridgeFile>,
    ) {
        // Shuffle, Play next, Add to queue, a divider, Edit…, Manage storage….
        self.open_options();
        self.within(album_page_sheet("Choose Manage storage", 2), |stage| {
            // The sheet's reads wait for their answers, so the window settles only after them.
            stage.grid.window.click("menu-line-5");
            stage.grid.answer_before_any_frame();
            let id = Some(release.to_owned());
            let band = KeyedDetailDelivery { id, value: Some(band) };
            stage.storage.release_band_read().owe(Ok(band));
            let id = Some(first_files_request(release));
            let files = KeyedDetailDelivery { id, value: Some(files) };
            stage.storage.release_files_read().owe(Ok(files));
            stage.grid.settle();
        });
    }

    /// Close the page from elsewhere in the app, with what is open over it.
    pub(super) fn close_elsewhere(&mut self) {
        let ui = self.grid.ui.clone();
        self.grid.window.visual.update(|_, cx| {
            ui.update(cx, |ui, cx| ui.select_album(None, cx));
        });
        self.grid.settle();
    }

    /// The arguments of each call named `name` that core received.
    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        self.grid.line.arguments(name)
    }

    /// The title of the error that the app's alert shows in this window.
    pub(super) fn alert_title(&mut self) -> Option<String> {
        let (alert, grid) = (self.alert.clone(), &mut self.grid);
        let window = grid.window.visual.update(|window, _| window.window_handle().window_id());
        grid.read(|cx| match &alert.read(cx).shown(window)?.alert {
            AppAlert::Error { title, .. } => title.clone(),
            AppAlert::CutOff { .. } => None,
        })
    }

    /// The line of the error that the app's alert shows in this window.
    pub(super) fn alert_line(&mut self) -> Option<String> {
        let (alert, grid) = (self.alert.clone(), &mut self.grid);
        let window = grid.window.visual.update(|window, _| window.window_handle().window_id());
        grid.read(|cx| alert.read(cx).shown_error(window).map(|error| error.line.clone()))
    }

    /// The words the window paints.
    pub(super) fn words(&mut self) -> Vec<String> {
        self.grid.window.painted_words()
    }

    /// The names of the images and controls the window paints.
    pub(super) fn labels(&mut self) -> Vec<String> {
        let painted = self.grid.window.painted_elements();
        painted.into_iter().map(|(_, label, _)| label).collect()
    }

    /// Press each of `keys`, which move through the open menu.
    pub(super) fn walk_menu(&mut self, keys: &str) {
        for key in keys.split(' ') {
            self.within(album_page_press("Move through the menu", 0), |stage| {
                stage.grid.window.shortcut(key);
                stage.grid.settle();
            });
        }
    }

    /// Close the window.
    pub(super) fn finish(self) {
        let Self { grid, handle, storage, preferences, .. } = self;
        drop((handle, storage));
        grid.finish();
        drop(preferences);
    }
}
