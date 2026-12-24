//! The album grid in a test window, over a fake library's reads.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::Arc,
};

use bae_gpui_album_grid::{AlbumCardCommand, AlbumGridHost, AlbumGridListSlot, GpuiAlbumGrid};
use bae_gpui_app_host::FakeApp;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows, BridgeCreditLine,
    BridgeCreditedName, BridgeLibraryBrowseSection, BridgeSortCriterion, BridgeSortDirection,
    BridgeSortField, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageStore, Library, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus,
    view_work_counter::{ElementWork, ViewWorkCounter, WindowWork},
};
use bae_gpui_components::SidePaneMotion;
use bae_gpui_fake_core::{
    FakeAlbumBrowse, FakeAlbumListing, FakeAppHandle, FakeBridgeHost, FakeImages, FakeLibrary,
    OwedAnswers,
};
use bae_gpui_services::ui_store::{TrackFlash, UiStore};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
pub(crate) use bae_gpui_work_budgets::{spring_closing_budget, spring_opening_budget};
use gpui::{px, size, App, Entity, MouseButton, Pixels, WindowHandle};
use tempfile::TempDir;

use crate::{
    grid_window::{open_grid, GridHost, GridReads, GridWindowParts, OpeningGrid},
    main_window_parts::MainWindowParts,
    test_detail::{TestDetail, TestDetails, DETAIL_HEIGHT},
};

/// The credit line that names `artists`.
pub(crate) fn credits(artists: &[&str]) -> BridgeCreditLine {
    let name =
        |artist: &&str| BridgeCreditedName { name: (*artist).into(), join: None, link: None };
    BridgeCreditLine { names: artists.iter().map(name).collect() }
}

/// An album of the test library, credited to `artists`.
pub(crate) fn album(number: usize, artist: &str) -> BridgeAlbumAppearance {
    let line = credits(&[artist]);
    BridgeAlbumAppearance {
        album: BridgeAlbum {
            id: format!("album-{number}"),
            title: format!("Album {number}"),
            year: Some(1990),
            is_compilation: false,
            artist_line: line.clone(),
            primary_release_id: format!("release-{number}"),
            cover: None,
        },
        primary_release_unplayable: false,
        display_artist_line: Some(line),
    }
}

/// Albums in the flat grid's order, and each artist's albums for the grouped
/// grid.
pub(crate) struct Albums {
    pub(crate) flat: Vec<BridgeAlbumAppearance>,
    pub(crate) groups: Vec<(String, Vec<BridgeAlbumAppearance>)>,
}

impl Albums {
    /// `count` albums by one artist.
    pub(crate) fn flat(count: usize) -> Self {
        Self {
            flat: (1..=count).map(|number| album(number, "Mara Quill")).collect(),
            groups: vec![],
        }
    }

    /// Albums in groups of `sizes`, the groups' artists named in order.
    pub(crate) fn grouped(sizes: &[usize]) -> Self {
        let mut number = 0;
        let groups: Vec<_> = sizes
            .iter()
            .zip(1..)
            .map(|(size, group)| {
                let artist = format!("artist-{group}");
                let albums = (0..*size)
                    .map(|_| {
                        number += 1;
                        album(number, &artist)
                    })
                    .collect::<Vec<_>>();
                (artist, albums)
            })
            .collect();
        let flat = groups.iter().flat_map(|(_, albums)| albums.clone()).collect();
        Self { flat, groups }
    }

    /// What the fake library's album reads list for these albums.
    fn listed(
        &self,
    ) -> (
        impl Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync + 'static,
        Vec<BridgeLibraryBrowseSection>,
    ) {
        let flat = self.flat.clone();
        let grouped: Vec<_> = self.groups.iter().flat_map(|(_, albums)| albums.clone()).collect();
        let rows = move |list| {
            let BridgeAlbumsList::AlbumGrid { group_by_artist, sort } = list else {
                panic!("the grid reads only its own list")
            };
            let mut rows = if group_by_artist { grouped.clone() } else { flat.clone() };
            // `flat` is in the order the grid opens in, which is descending.
            if sort.iter().any(|term| term.direction == BridgeSortDirection::Ascending) {
                rows.reverse();
            }
            BridgeAlbumsListRows::Albums { rows }
        };
        (rows, self.sections())
    }

    fn sections(&self) -> Vec<BridgeLibraryBrowseSection> {
        let mut first = 0;
        self.groups
            .iter()
            .map(|(artist, albums)| {
                let section = BridgeLibraryBrowseSection {
                    id: artist.clone(),
                    title: artist.clone(),
                    image: None,
                    first_position: first,
                    album_count: albums.len() as u64,
                    artist_lines: vec![true; albums.len()],
                };
                first += albums.len() as u64;
                section
            })
            .collect()
    }
}

/// A frame at 60 Hz.
const FRAME: std::time::Duration = std::time::Duration::from_nanos(16_666_667);

pub(crate) struct GridFixture {
    app: FakeApp,
    pub(crate) window: HarnessWindow,
    host: WindowHandle<GridHost<FakeImages>>,
    pub(crate) grid: Entity<GpuiAlbumGrid<FakeImages>>,
    pub(crate) line: OwedAnswers,
    listing: FakeAlbumListing,
    settling: Settling,
    count: UnansweredCount,
    images: ImageStore<FakeImages>,
    pub(crate) ui: Entity<UiStore>,
    grouped: Rc<Cell<bool>>,
    slot: Entity<AlbumGridListSlot>,
    pub(crate) side_pane: Rc<SidePaneMotion>,
    pub(crate) offsets: Rc<RefCell<Vec<Pixels>>>,
    commands: Rc<RefCell<Vec<AlbumCardCommand>>>,
    details: TestDetails,
    /// The tracks the grid flashed, in order.
    flashes: Rc<RefCell<Vec<String>>>,
    counter: ViewWorkCounter,
    /// The time from one frame the window shows to the next.
    frame_time: std::time::Duration,
    /// The id of each card of the albums the fixture opened with.
    pub(crate) card_ids: Vec<&'static str>,
    _preferences: TempDir,
}

/// The fake library that a grid's host reads and writes.
pub(crate) struct HostedLibrary {
    pub(crate) core: Arc<FakeBridgeHost>,
    pub(crate) handle: Arc<FakeAppHandle>,
    pub(crate) images: ImageStore<FakeImages>,
    /// Answers the reads of `images`.
    pub(crate) pictures: FakeImages,
    /// Counts the reads and commands that core has not answered.
    pub(crate) unanswered: UnansweredCount,
}

/// The most cards the rows near an 800 by 600 view have: four rows of three.
pub(crate) const NEAR: usize = 12;

/// How many cards' words the grid shaped in `work`, which it does once as it
/// first builds a card.
pub(crate) fn shaped_cards(work: &HashMap<gpui::WindowId, WindowWork>) -> usize {
    work.values()
        .filter_map(|work| work.element_work.get(&("album grid", ElementWork::Shaping)))
        .sum()
}

/// The view the tests draw the grid in.
pub(crate) const WIDTH: f32 = 800.;
pub(crate) const HEIGHT: f32 = 600.;

/// The work limit of one press on the grid or a menu of it.
pub(crate) fn press_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        4,
        "GPUI draws the focus moving and the drag it arms on the press, then the release and \
         what the press changes",
    )
}

/// The work limit of a press on a card that opens an album.
pub(crate) fn opening_budget(interaction: &'static str) -> WorkBudget {
    press_budget(interaction).allow_draws(
        6,
        "a press's four draws, core's place of the open album's card and the list's rows, which \
         say which of them is that card",
    )
}

/// The height of a detail at `bounds`. A closed one has none.
pub(crate) fn height_of(bounds: Option<gpui::Bounds<Pixels>>) -> Pixels {
    bounds.map_or(Pixels::ZERO, |bounds| bounds.size.height)
}

/// The work limit of one turn of the wheel over the grid.
pub(crate) fn scroll_budget() -> WorkBudget {
    WorkBudget::discrete("Scroll the grid")
        .allow_draws(3, "the wheel's draw and the list's rows at the window the scroll asks for")
}

/// The work limit of a reveal from elsewhere in the app, with no motion.
pub(crate) fn reveal_budget() -> WorkBudget {
    WorkBudget::discrete("Reveal a track").allow_draws(
        8,
        "the reveal, core's place of the album's card, the rows at that place and the scroll to \
         the track's row",
    )
}

/// The work limit of turning grouping by artist on or off.
pub(crate) fn grouping_budget() -> WorkBudget {
    WorkBudget::discrete("Group the albums by artist").allow_draws(
        6,
        "the new reads, then the list's count, artists' groups and rows, and core's place of the \
         card on top",
    )
}

impl GridFixture {
    /// Longer than any spring takes.
    const SPRINGS_TIME: std::time::Duration = std::time::Duration::from_millis(667);

    /// How often the grid has told the heading where to be.
    pub(crate) fn offsets_reported(&self) -> usize {
        self.offsets.borrow().len()
    }

    /// Where the grid last told the heading over it to be.
    pub(crate) fn offset(&self) -> Pixels {
        self.offsets.borrow().last().copied().unwrap_or(Pixels::ZERO)
    }

    pub(crate) async fn open(albums: Albums) -> Self {
        Self::open_ranging(albums, Vec::new()).await
    }

    /// `range` is what core answers a shift-click's range with.
    pub(crate) async fn open_ranging(albums: Albums, range: Vec<String>) -> Self {
        let commands = Rc::new(RefCell::new(Vec::new()));
        let details = TestDetails::default();
        let (picked, asked) = (commands.clone(), details.clone());
        let host = move |_, window: GridWindowParts| {
            let GridWindowParts { ui, stack, .. } = window;
            AlbumGridHost::new(
                move |command, _, _| picked.borrow_mut().push(command),
                move |album, rows, _, cx| asked.build(album, rows, &ui, &stack, cx),
                |error| panic!("{error}"),
            )
        };
        let mut fixture = Self::open_hosting(albums, range, |_| {}, host).await;
        fixture.commands = commands;
        fixture.details = details;
        fixture
    }

    /// Open the grid over `albums`, on a fake library that `script` sets up further. `host`
    /// gives the grid's callbacks.
    #[expect(
        clippy::disallowed_methods,
        reason = "the test keeps its sort preferences in its own temporary folder"
    )]
    pub(crate) async fn open_hosting(
        albums: Albums,
        range: Vec<String>,
        script: impl FnOnce(&mut FakeLibrary),
        host: impl FnOnce(HostedLibrary, GridWindowParts) -> AlbumGridHost + 'static,
    ) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        app.settle().unwrap();
        let core = Arc::new(FakeBridgeHost::empty_device());
        let line = core.line.clone();
        // A test names its controls by string slices that live as long as it does.
        // A card of the grouped grid also has its artist's group in its name.
        let flat = albums.flat.iter().map(|row| ("", row));
        let grouped = albums
            .groups
            .iter()
            .flat_map(|(artist, rows)| rows.iter().map(move |row| (artist.as_str(), row)));
        let card_ids = flat
            .chain(grouped)
            .map(|(group, row)| {
                &*Box::leak(format!("album-card-{}-{group}", row.album.id).into_boxed_str())
            })
            .collect();
        let (rows, sections) = albums.listed();
        let mut browse = FakeAlbumBrowse::new(line.clone(), rows, sections);
        browse.range = range;
        let listing = browse.listing.clone();
        let mut fake = FakeLibrary::new("grid-library");
        fake.browse = browse;
        script(&mut fake);
        let handle = core.prepared(Arc::new(fake)).open(false).expect("the fake library opens");
        let library =
            Rc::new(Library::new(handle.clone(), Arc::new(RecordingBugReporter::default())));
        let pictures = FakeImages::new(line.clone());
        let images = ImageStore::new(Arc::new(pictures.clone()), app.cx.executor());
        let preferences = tempfile::tempdir().unwrap();
        let count = UnansweredCount::default();
        let grouped = Rc::new(Cell::new(false));
        let hosted = HostedLibrary {
            core,
            handle,
            images: images.clone(),
            pictures,
            unanswered: count.clone(),
        };
        let flashes: Rc<RefCell<Vec<String>>> = Rc::default();
        let (settling, counter, opening) = app.cx.update(|cx| {
            focus::bind_keys(cx);
            let counter = ViewWorkCounter::install(cx);
            let settling = Settling::install(cx, line.clone());
            let reads = GridReads {
                library,
                images: images.clone(),
                unanswered: count.clone(),
                grouped: grouped.clone(),
            };
            let host = move |window| host(hosted, window);
            let opening = open_grid(reads, preferences.path(), host, cx);
            let flashed = flashes.clone();
            cx.subscribe(&opening.ui, move |_, flash: &TrackFlash, _| {
                flashed.borrow_mut().push(flash.0.clone())
            })
            .detach();
            (settling, counter, opening)
        });
        let OpeningGrid { ui, slot, side_pane, offsets, window: opening } = opening;
        app.cx.run_until_parked();
        let host = opening.await.unwrap();
        let grid = app.cx.read(|cx| host.read(cx).map(|host| host.grid.clone())).unwrap();
        let mut window = HarnessWindow::new(host.into(), &app.cx);
        window.resize(size(px(WIDTH), px(HEIGHT)));
        window.scale(1.);
        window.visual.update(|window, _| window.activate_window());
        let fixture = Self {
            app,
            window,
            host,
            grid,
            line,
            listing,
            settling,
            count,
            images,
            ui,
            grouped,
            slot,
            side_pane,
            offsets,
            commands: Rc::default(),
            details: TestDetails::default(),
            flashes,
            counter,
            frame_time: FRAME,
            card_ids,
            _preferences: preferences,
        };
        fixture.settle();
        fixture.counter.take();
        fixture
    }

    pub(crate) fn settle(&self) {
        // The count includes a pending command. The fake answers a command only
        // while the harness waits for no read that has yet to reach it, so the
        // commands the fake holds are left out.
        self.settling
            .wait(&self.app.cx, |_| {
                (self.count.value() + self.images.unanswered_images())
                    .saturating_sub(self.line.snapshot().pending_calls.len())
            })
            .unwrap();
    }

    /// List `albums` from now on, as after a write that changes them.
    pub(crate) fn change(&mut self, albums: Albums) {
        let (rows, sections) = albums.listed();
        self.listing.change(rows, sections);
        self.settle();
    }

    /// List `albums` from now on and stop at the first draw with every answer
    /// the change asks for, before any frame of a motion.
    pub(crate) fn change_to_first_draw(&mut self, albums: Albums) {
        let (rows, sections) = albums.listed();
        self.listing.change(rows, sections);
        self.answer_before_any_frame();
    }

    /// List `albums` from now on, handing the grid one read's answer at a time
    /// and running `check` on what it draws after each. The answers come in
    /// the order their reads opened.
    pub(crate) fn change_by_steps(&mut self, albums: Albums, check: impl FnMut(&mut Self)) {
        self.change_handing_on(albums, |line| line.hand_on_next(), check);
    }

    /// [`GridFixture::change_by_steps`], with core's places of cards answered
    /// before the other reads.
    pub(crate) fn change_place_first(&mut self, albums: Albums, check: impl FnMut(&mut Self)) {
        let next =
            |line: &OwedAnswers| line.hand_on("subscribe_album_place") || line.hand_on_next();
        self.change_handing_on(albums, next, check);
    }

    fn change_handing_on(
        &mut self,
        albums: Albums,
        hand_on: impl Fn(&OwedAnswers) -> bool,
        mut check: impl FnMut(&mut Self),
    ) {
        let (rows, sections) = albums.listed();
        self.listing.change(rows, sections);
        self.app.cx.run_until_parked();
        while hand_on(&self.line) {
            self.app.cx.run_until_parked();
            check(self);
        }
        self.settle();
    }

    /// Fail core's reads of where a card of `album` is from now on.
    pub(crate) fn fail_places(&mut self, album: &str) {
        self.listing.fail_places(album);
        self.settle();
    }

    /// Resize the grid's window to `width`, which changes its columns.
    pub(crate) fn change_columns(&mut self, width: f32) {
        let budget = WorkBudget::discrete("Change the grid's columns")
            .allow_draws(3, "the resize's draws and the list's rows at the positions now in view");
        self.within(budget, |fixture| {
            fixture.window.resize(size(px(width), px(HEIGHT)));
            fixture.settle();
        });
    }

    /// Make the grid's view `height` high.
    pub(crate) fn resize_height(&mut self, height: f32) {
        self.resize(WIDTH, height);
    }

    /// Make the grid's window `width` by `height`.
    pub(crate) fn resize(&mut self, width: f32, height: f32) {
        self.window.resize(size(px(width), px(height)));
        self.settle();
    }

    /// Resize the grid's window to `width` and stop at its first draw, before
    /// any frame of a motion.
    pub(crate) fn resize_to_first_draw(&mut self, width: f32) {
        let height = self.window.visual.update(|window, _| window.viewport_size().height);
        self.window.resize(size(px(width), height));
        self.app.cx.run_until_parked();
    }

    /// Hand the grid the answers it waits for, and draw each, before any frame
    /// of a motion.
    pub(crate) fn answer_before_any_frame(&mut self) {
        self.answer_reading_each(|_| {});
    }

    /// Hand on each answer the fake owes, one at a time, and `read` the window before the first
    /// and after each.
    pub(crate) fn answer_reading_each<T>(
        &mut self,
        mut read: impl FnMut(&mut Self) -> T,
    ) -> Vec<T> {
        self.app.cx.run_until_parked();
        let mut seen = vec![read(self)];
        while self.line.hand_on_next() {
            self.app.cx.run_until_parked();
            seen.push(read(self));
        }
        seen
    }

    /// Show the window's frames `hz` times a second from now on, in place of
    /// 60.
    pub(crate) fn show_at(&mut self, hz: u32) {
        self.frame_time = std::time::Duration::from_secs(1) / hz;
    }

    /// Show the window's next frame, one refresh after the one before.
    pub(crate) fn frame(&mut self) {
        self.app.cx.executor().advance_clock(self.frame_time);
        self.window.visual.update(|window, cx| {
            let callbacks = window.simulate_next_frame(cx);
            ViewWorkCounter::callbacks(window, cx, callbacks);
        });
        self.app.cx.run_until_parked();
    }

    /// Let longer than any spring takes pass, with no frame drawn.
    pub(crate) fn pass_the_springs(&mut self) {
        self.app.cx.executor().advance_clock(Self::SPRINGS_TIME);
    }

    /// How opaque the panel of the open detail, and the view in it, paint.
    pub(crate) fn detail_opacities(&mut self, button: &'static str) -> (f32, f32) {
        let panel = self.bounds("album-detail").expect("a detail shows");
        let button = self.bounds(button).expect("the detail's button shows");
        let quads = self.window.visual.update(|window, _| window.painted_quads());
        // The panel's border has the same bounds and no background.
        let alpha = |bounds: gpui::Bounds<Pixels>| {
            let scaled = bounds.scale(1.);
            quads
                .iter()
                .filter(|quad| quad.bounds == scaled)
                .find_map(|quad| quad.background.as_solid().filter(|color| color.a > 0.))
                .map_or(0., |color| color.a)
        };
        (alpha(panel), alpha(button))
    }

    /// Click the control `id` and stop at the first draw with every answer the
    /// click asks for, before any frame of a motion.
    pub(crate) fn click_to_first_draw(&mut self, id: &'static str) {
        self.window.click(id);
        self.answer_before_any_frame();
    }

    /// Show the frames of a motion, more of them than the slowest spring takes,
    /// and take what `controls` cover in each.
    pub(crate) fn motion_frames(
        &mut self,
        controls: &[&'static str],
    ) -> Vec<Vec<Option<gpui::Bounds<Pixels>>>> {
        self.each_motion_frame(|fixture| fixture.covered(controls))
    }

    /// Show the frames of a motion, more of them than the slowest spring takes,
    /// and `read` each.
    pub(crate) fn each_motion_frame<T>(&mut self, mut read: impl FnMut(&mut Self) -> T) -> Vec<T> {
        let frames = Self::SPRINGS_TIME.as_nanos() / self.frame_time.as_nanos();
        (0..frames)
            .map(|_| {
                self.frame();
                read(self)
            })
            .collect()
    }

    /// What each of `controls` covers now.
    pub(crate) fn covered(
        &mut self,
        controls: &[&'static str],
    ) -> Vec<Option<gpui::Bounds<Pixels>>> {
        controls.iter().map(|id| self.bounds(id)).collect()
    }

    /// Let the grid's motions run, which the fake app holds still.
    pub(crate) fn allow_motion(&mut self) {
        self.app.cx.update(|cx| cx.set_reduce_motion(false));
    }

    /// Show the end of each motion at once from now on.
    pub(crate) fn reduce_motion(&mut self) {
        self.app.cx.update(|cx| cx.set_reduce_motion(true));
    }

    /// Follow the library's full-width setting.
    pub(crate) fn set_full_width(&mut self, full_width: bool) {
        self.grid.update(&mut self.app.cx, |grid, cx| grid.set_full_width(full_width, cx));
    }

    /// Stand the grid in the main window's layout, under the library's heading.
    pub(crate) fn stand_in_main_window(&mut self) {
        let (grid, side_pane) = (self.grid.clone(), self.side_pane.clone());
        self.host
            .update(&mut self.app.cx, |host, _, cx| {
                let theme = host.theme.read(cx).theme();
                host.parts = Some(MainWindowParts::new(grid, side_pane, theme, cx));
                cx.notify();
            })
            .unwrap();
        self.settle();
    }

    /// Change what the main window shows, and stop at its first draw, before any frame of a
    /// motion.
    pub(crate) fn show_parts(&mut self, change: impl FnOnce(&mut MainWindowParts<FakeImages>)) {
        self.host
            .update(&mut self.app.cx, |host, _, cx| {
                change(host.parts.as_mut().expect("the grid stands in the main window"));
                cx.notify();
            })
            .unwrap();
        self.app.cx.run_until_parked();
    }

    /// What `read` takes of the main window's parts.
    pub(crate) fn read_parts<T>(
        &self,
        read: impl FnOnce(&MainWindowParts<FakeImages>, &App) -> T,
    ) -> T {
        self.read(|cx| {
            let host = self.host.read(cx).expect("the window is open");
            read(host.parts.as_ref().expect("the grid stands in the main window"), cx)
        })
    }

    /// Tell the grid whether the side pane is open beside it.
    pub(crate) fn set_side_pane_open(&mut self, open: bool) {
        self.app.cx.read(|cx| {
            self.side_pane.turn(open, cx.background_executor().now(), cx.reduce_motion())
        });
    }

    /// The album whose detail the app is to show.
    pub(crate) fn open_album(&self) -> Option<String> {
        self.read(|cx| self.ui.read(cx).album_request().map(|request| request.album_id))
    }

    /// List `tracks` tracks in each detail built from now on.
    pub(crate) fn list_tracks(&self, tracks: usize) {
        self.details.tracks.set(tracks);
    }

    /// Reveal `album`, and the track `track` of it, as the app's other places
    /// do.
    pub(crate) fn reveal(&mut self, album: &str, track: Option<usize>) {
        self.ask_to_reveal(album, track);
        self.settle();
    }

    /// Reveal as [`Self::reveal`] does, and stop at the first draw with every
    /// answer it asks for, before any frame of a motion.
    pub(crate) fn reveal_to_first_draw(&mut self, album: &str, track: Option<usize>) {
        self.ask_to_reveal(album, track);
        self.answer_before_any_frame();
    }

    /// Reveal `album` as [`Self::reveal`] does, and draw before the library
    /// answers the reads the reveal starts.
    pub(crate) fn reveal_before_answers(&mut self, album: &str) {
        self.ask_to_reveal(album, None);
        self.app.cx.run_until_parked();
    }

    fn ask_to_reveal(&mut self, album: &str, track: Option<usize>) {
        self.app.cx.update(|cx| {
            let track = track.map(|track| format!("{album}-track-{track}"));
            self.ui.update(cx, |ui, cx| ui.navigate_to_album(album.into(), track, None, cx));
        });
    }

    /// The tracks flashed since this was last asked.
    pub(crate) fn flashed(&self) -> Vec<String> {
        self.flashes.take()
    }

    /// Whether the whole of the control `id` shows in the window.
    pub(crate) fn shows_whole(&mut self, id: &'static str) -> bool {
        let bounds = self.bounds(id).unwrap_or_else(|| panic!("no control {id}"));
        let height = self.window.visual.update(|window, _| window.viewport_size().height);
        bounds.top() >= px(0.) && bounds.bottom() <= height
    }

    /// Leave each detail built from now on with its album to read.
    pub(crate) fn hold_details(&self) {
        self.details.unread.set(true);
    }

    /// The detail of `album` reads it.
    pub(crate) fn read_detail(&mut self, album: &str) {
        self.change_detail(album, |detail| detail.height = Some(px(DETAIL_HEIGHT)));
    }

    /// The detail of `album` lists `tracks` tracks from now on, as when the
    /// person picks another release of it.
    pub(crate) fn detail_lists(&mut self, album: &str, tracks: usize) {
        self.change_detail(album, |detail| detail.tracks = tracks);
    }

    fn change_detail(&mut self, album: &str, change: impl FnOnce(&mut TestDetail)) {
        self.app.cx.update(|cx| {
            self.details.newest(album, cx).update(cx, |detail, cx| {
                change(detail);
                cx.notify();
            });
        });
        self.settle();
    }

    /// Sort the albums the other way up, as the library's heading does.
    pub(crate) fn reverse_sort(&mut self) {
        let slot = self.slot.clone();
        self.app.cx.update(|cx| {
            slot.update(cx, |slot, cx| {
                let mut sort = slot.sort().clone();
                sort.set_direction(BridgeSortField::DateAdded, BridgeSortDirection::Ascending)
                    .expect("the grid sorts by date added");
                slot.set_sort(sort, |error, _| panic!("{error}"), cx);
            })
        });
        self.settle();
    }

    /// Turn grouping by artist on or off, as the library's heading does.
    pub(crate) fn group_by_artist(&mut self, grouped: bool) {
        self.ask_to_group(grouped);
        self.settle();
    }

    /// Ask for the list grouped by artist, or not. Its answer waits for the
    /// test to hand it on.
    pub(crate) fn ask_to_group(&mut self, grouped: bool) {
        self.grouped.set(grouped);
        let slot = self.slot.clone();
        self.app.cx.update(|cx| slot.update(cx, |slot, cx| slot.reload(cx)));
    }

    /// Turn grouping by artist on, then scroll to the top of the list: the grid
    /// keeps the album on top in place, with its artist's heading above the view.
    pub(crate) fn group_and_scroll_to_top(&mut self) {
        self.group_by_artist(true);
        self.scroll(-HEIGHT);
    }

    /// The work the test's window has done since it was last taken.
    pub(crate) fn work(&self) -> HashMap<gpui::WindowId, WindowWork> {
        self.counter.take()
    }

    /// Run `input` and hold the work it took to `budget`.
    pub(crate) fn within(&mut self, budget: WorkBudget, input: impl FnOnce(&mut Self)) {
        self.counter.take();
        input(self);
        budget.check(&self.counter.take()).unwrap();
    }

    /// Scroll `points` down the grid with the wheel.
    pub(crate) fn scroll(&mut self, points: f32) {
        self.scroll_before_answers(points);
        self.settle();
    }

    /// Scroll as [`GridFixture::scroll`] does, and draw before the library
    /// answers the reads the scroll starts.
    pub(crate) fn scroll_before_answers(&mut self, points: f32) {
        self.window.visual.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(WIDTH / 2.), px(HEIGHT / 2.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-points))),
            ..Default::default()
        });
        self.app.cx.run_until_parked();
    }

    /// Open `album` from elsewhere than its card, as a search result does.
    pub(crate) fn open_elsewhere(&mut self, album: &str) {
        let ui = self.ui.clone();
        let album = album.to_owned();
        self.app.cx.update(|cx| ui.update(cx, |ui, cx| ui.select_album(Some(album), cx)));
        self.settle();
    }

    /// The sort the grid's list is in.
    pub(crate) fn sort(&self) -> Vec<BridgeSortCriterion> {
        self.read(|cx| self.slot.read(cx).shown_sort().expect("the grid's list is shown").bridge())
    }

    pub(crate) fn bounds(&mut self, id: &'static str) -> Option<gpui::Bounds<Pixels>> {
        self.window.visual.debug_bounds(id)
    }

    /// The top edge of the control `id`, which the window draws.
    pub(crate) fn top_of(&mut self, id: &'static str) -> Pixels {
        self.bounds(id).unwrap_or_else(|| panic!("no control {id}")).origin.y
    }

    /// Click the control `id` with `modifiers` held.
    pub(crate) fn click_holding(&mut self, id: &'static str, modifiers: gpui::Modifiers) {
        let center = self.bounds(id).unwrap_or_else(|| panic!("no control {id}")).center();
        self.window.visual.simulate_click(center, modifiers);
        self.settle();
    }

    pub(crate) fn click(&mut self, id: &'static str) {
        self.click_holding(id, gpui::Modifiers::none());
    }

    /// Press Tab, which moves the focus to the next control.
    pub(crate) fn tab(&mut self) {
        self.window.shortcut("tab");
        self.settle();
    }

    /// Press Shift-Tab, which moves the focus to the control before, and stop
    /// before any frame of a motion.
    pub(crate) fn tab_back(&mut self) {
        self.window.shortcut("shift-tab");
        self.answer_before_any_frame();
    }

    /// Press Escape, which closes the menu that is open, and stop before any
    /// frame of a motion.
    pub(crate) fn escape(&mut self) {
        self.window.shortcut("escape");
        self.answer_before_any_frame();
    }

    /// Whether the button of the detail of `album` has the focus.
    pub(crate) fn detail_has_focus(&mut self, album: &str) -> bool {
        self.window
            .visual
            .update(|window, cx| self.details.newest(album, cx).read(cx).close.is_focused(window))
    }

    /// Press Space, which presses the control that has the focus.
    pub(crate) fn press_space(&mut self) {
        self.window.press_space();
        self.settle();
    }

    /// Right-click the control `id`.
    pub(crate) fn right_click(&mut self, id: &'static str) {
        let center = self.bounds(id).unwrap_or_else(|| panic!("no control {id}")).center();
        let none = gpui::Modifiers::none();
        self.window.visual.simulate_mouse_down(center, MouseButton::Right, none);
        self.window.visual.simulate_mouse_up(center, MouseButton::Right, none);
        self.settle();
    }

    /// Move the pointer over the control `id`.
    pub(crate) fn point_at(&mut self, id: &'static str) {
        let center = self.bounds(id).unwrap_or_else(|| panic!("no control {id}")).center();
        self.window.visual.simulate_mouse_move(center, None, gpui::Modifiers::none());
        self.settle();
    }

    /// The commands picked from the cards' menus.
    pub(crate) fn commands(&self) -> Vec<AlbumCardCommand> {
        self.commands.borrow().clone()
    }

    /// The names of the cards the window shows as picked, which a screen
    /// reader reads.
    pub(crate) fn cards_shown_picked(&mut self) -> Vec<String> {
        self.cards_shown("selected", "/aria/label")
    }

    /// Check that the window shows the cards `ids` as open and no other,
    /// which a screen reader reads.
    pub(crate) fn assert_shows_open(&mut self, ids: &[&'static str]) {
        let open = self.cards_shown("expanded", "/element_id");
        let wanted: Vec<_> =
            ids.iter().map(|id| format!("{:?}", gpui::ElementId::from(*id))).collect();
        assert_eq!(open, wanted);
    }

    /// Whether a screen reader skips the control `id`, which is inside a node
    /// it skips, as a closing detail's view is.
    pub(crate) fn screen_reader_skips(&mut self, id: &'static str) -> bool {
        self.window.activate_accessibility();
        self.app.cx.run_until_parked();
        let tree = self.window.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let element = format!("{:?}", gpui::ElementId::from(id));
        let (mut node, _) = nodes
            .iter()
            .find(|(_, node)| node["element_id"] == element.as_str())
            .unwrap_or_else(|| panic!("no node {id}: {tree}"));
        while let Some((parent, above)) = nodes.iter().find(|(_, above)| {
            above["children"]
                .as_array()
                .is_some_and(|children| children.iter().any(|child| child.as_str() == Some(node)))
        }) {
            let named = above["element_id"].as_str();
            if named.is_some_and(|named| named.contains("album-detail-content-")) {
                return true;
            }
            node = parent;
        }
        false
    }

    /// The role and name of each node a screen reader reads inside the card
    /// `id`, in the order it reads them.
    pub(crate) fn card_reads(&mut self, id: &'static str) -> Vec<(String, String)> {
        self.window.activate_accessibility();
        self.settle();
        let tree = self.window.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let element = format!("{:?}", gpui::ElementId::from(id));
        let card = nodes
            .values()
            .find(|node| node["element_id"] == element.as_str())
            .unwrap_or_else(|| panic!("no card {id}: {tree}"));
        card["children"]
            .as_array()
            .expect("a card has children")
            .iter()
            .map(|child| {
                let aria = &nodes[child.as_str().expect("a child is a node's ID")]["aria"];
                let text = |name: &str| {
                    let text = aria[name].as_str();
                    text.unwrap_or_else(|| panic!("a node of {id} has no {name}: {tree}"))
                        .to_owned()
                };
                (text("role"), text("label"))
            })
            .collect()
    }

    /// The controls among `ids` in the order a screen reader reads them.
    pub(crate) fn read_order(&mut self, ids: &[&'static str]) -> Vec<&'static str> {
        self.window.activate_accessibility();
        self.settle();
        let elements: Vec<_> =
            ids.iter().map(|id| (format!("{:?}", gpui::ElementId::from(*id)), *id)).collect();
        let read = self.window.read_in_order().into_iter();
        read.filter_map(|node| {
            elements.iter().find(|(element, _)| node["element_id"] == element.as_str())
        })
        .map(|(_, id)| *id)
        .collect()
    }

    /// The text at the JSON pointer `text` of each node the accessibility
    /// tree marks `flag`, sorted.
    fn cards_shown(&mut self, flag: &str, text: &str) -> Vec<String> {
        self.window.activate_accessibility();
        self.settle();
        let tree = self.window.tree();
        let mut texts: Vec<_> = tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"][flag] == true)
            .map(|node| {
                let shown = node.pointer(text).and_then(|shown| shown.as_str());
                shown.expect("a card has a name and an ID").to_owned()
            })
            .collect();
        texts.sort();
        texts
    }

    pub(crate) fn read<T>(&self, read: impl FnOnce(&gpui::App) -> T) -> T {
        self.app.cx.read(read)
    }

    /// List `albums` from now on, handing the grid the artists' groups, core's
    /// places of cards and the window of the new list before its count.
    pub(crate) fn change_before_the_count(&mut self, albums: Albums) {
        let (rows, sections) = albums.listed();
        self.listing.change(rows, sections);
        self.app.cx.run_until_parked();
        for read in ["subscribe_album_sections", "subscribe_album_place", "subscribe_list_view"] {
            assert!(self.line.hand_on(read), "{read} has a new answer");
            self.app.cx.run_until_parked();
        }
        self.settle();
    }

    pub(crate) fn finish(mut self) {
        // A motion asks for frames until it rests.
        self.pass_the_springs();
        self.frame();
        self.window.visual.update(|window, _| window.remove_window());
        self.settle();
        drop(self.slot);
        self.app.finish();
    }
}
