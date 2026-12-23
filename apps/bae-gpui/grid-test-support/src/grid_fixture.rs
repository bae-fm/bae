//! The album grid in a test window, over a fake library's reads.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::Arc,
};

use bae_gpui_album_grid::{
    AlbumCardCommand, AlbumGridHost, AlbumGridListSlot, AlbumGridLook, AlbumGridScrolled,
    AlbumGridStores, GpuiAlbumGrid,
};
use bae_gpui_app_host::FakeApp;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearance,
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows, BridgeCreditLine,
    BridgeCreditedName, BridgeLibraryBrowseSection, BridgeSortCriterion, BridgeSortDirection,
    BridgeSortField, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{AlbumGrouping, ImageStore, Library, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus,
    view_work_counter::{ElementWork, ViewWorkCounter, WindowWork},
    AnchorBounds, ContextMenu, GpuiMenuItem, MenuEntry, Presentations,
};
use bae_gpui_fake_core::{
    FakeAlbumBrowse, FakeAlbumListing, FakeBridgeHost, FakeImages, FakeLibrary, OwedAnswers,
};
use bae_gpui_services::{
    album_grid_selection::AlbumGridSelection, app_error_alert::AppErrorAlert,
    browse_list_slot::BrowseListSlot, drag_payload::DragSession, ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, prelude::FluentBuilder, px, size, AnyView, AppContext, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Render,
    StatefulInteractiveElement, Styled, WindowAppearance,
};
use tempfile::TempDir;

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

/// More frames than the slowest spring takes.
const MOTION_FRAMES: u32 = 40;

/// The height of the test's detail of an album once it has read it.
pub(crate) const DETAIL_HEIGHT: f32 = 200.;

/// Stands in the grid for the album page's detail: nothing until it has read
/// its album, then as tall as its height, with a button that closes it and has
/// a menu.
struct TestDetail {
    album: String,
    height: Option<Pixels>,
    close: FocusHandle,
    ui: Entity<UiStore>,
    stack: Entity<Presentations>,
}

impl Render for TestDetail {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let (album, ui) = (self.album.clone(), self.ui.clone());
        let button = self.album.clone();
        let menu = ContextMenu {
            stack: self.stack.clone(),
            focus: self.close.clone(),
            anchor: AnchorBounds::default(),
            entries: Rc::new(|_| vec![MenuEntry::Item(GpuiMenuItem::new("Test line", |_, _| {}))]),
        };
        div().debug_selector(move || format!("test-detail-{album}")).w_full().when_some(
            self.height,
            |detail, height| {
                let close = div()
                    .id("test-detail-close")
                    .debug_selector(move || format!("test-detail-close-{button}"))
                    .role(gpui::Role::Button)
                    .aria_label("Close")
                    .track_focus(&self.close)
                    .size(px(32.))
                    .bg(gpui::red())
                    .on_click(move |_, _, cx| {
                        ui.update(cx, |ui, cx| ui.select_album(None, cx));
                    });
                detail.h(height).child(menu.anchor.record()).child(menu.attach(close))
            },
        )
    }
}

/// The details the grid has asked for.
#[derive(Clone, Default)]
struct TestDetails {
    built: Rc<RefCell<Vec<Entity<TestDetail>>>>,
    /// Whether a detail built from now on still has its album to read.
    unread: Rc<Cell<bool>>,
}

impl TestDetails {
    /// The detail of `album` built last.
    fn newest(&self, album: &str, cx: &gpui::App) -> Entity<TestDetail> {
        let built = self.built.borrow();
        let detail = built.iter().rfind(|detail| detail.read(cx).album == album);
        detail.unwrap_or_else(|| panic!("no detail of {album}")).clone()
    }

    fn build(
        &self,
        album: &str,
        ui: &Entity<UiStore>,
        stack: &Entity<Presentations>,
        cx: &mut gpui::App,
    ) -> AnyView {
        let height = (!self.unread.get()).then_some(px(DETAIL_HEIGHT));
        let detail = cx.new(|cx| TestDetail {
            album: album.to_owned(),
            height,
            close: cx.focus_handle().tab_stop(true),
            ui: ui.clone(),
            stack: stack.clone(),
        });
        self.built.borrow_mut().push(detail.clone());
        detail.into()
    }
}

/// A window with the grid and the stack that shows its menus.
struct GridHost {
    root: FocusHandle,
    grid: Entity<GpuiAlbumGrid<FakeImages>>,
    stack: Entity<Presentations>,
}

impl Render for GridHost {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.grid.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

pub(crate) struct GridFixture {
    app: FakeApp,
    pub(crate) window: HarnessWindow,
    grid: Entity<GpuiAlbumGrid<FakeImages>>,
    pub(crate) line: OwedAnswers,
    listing: FakeAlbumListing,
    settling: Settling,
    count: UnansweredCount,
    images: ImageStore<FakeImages>,
    pub(crate) ui: Entity<UiStore>,
    grouped: Rc<Cell<bool>>,
    slot: Entity<AlbumGridListSlot>,
    pub(crate) offsets: Rc<RefCell<Vec<Pixels>>>,
    commands: Rc<RefCell<Vec<AlbumCardCommand>>>,
    details: TestDetails,
    counter: ViewWorkCounter,
    _preferences: TempDir,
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

/// The work limit of a press that opens a detail, or switches to another, on
/// the spring, at 60 Hz.
pub(crate) fn spring_opening_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(38, "the press, core's place and a draw on each frame of the spring")
}

/// The work limit of a press that closes a detail on the spring, at 60 Hz.
pub(crate) fn spring_closing_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(34, "the press and a draw on each frame of the spring")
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

/// The work limit of turning grouping by artist on or off.
pub(crate) fn grouping_budget() -> WorkBudget {
    WorkBudget::discrete("Group the albums by artist").allow_draws(
        6,
        "the new reads, then the list's count, artists' groups and rows, and core's place of the \
         card on top",
    )
}

impl GridFixture {
    pub(crate) async fn open(albums: Albums) -> Self {
        Self::open_ranging(albums, Vec::new()).await
    }

    /// `range` is what core answers a shift-click's range with.
    #[expect(
        clippy::disallowed_methods,
        reason = "the test keeps its sort preferences in its own temporary folder"
    )]
    pub(crate) async fn open_ranging(albums: Albums, range: Vec<String>) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        app.settle().unwrap();
        let core = FakeBridgeHost::empty_device();
        let line = core.line.clone();
        let (rows, sections) = albums.listed();
        let mut browse = FakeAlbumBrowse::new(line.clone(), rows, sections);
        browse.range = range;
        let listing = browse.listing.clone();
        let mut fake = FakeLibrary::new("grid-library");
        fake.browse = browse;
        let handle = core.prepared(Arc::new(fake)).open(false).expect("the fake library opens");
        let library = Rc::new(Library::new(handle, Arc::new(RecordingBugReporter::default())));
        let images = ImageStore::new(Arc::new(FakeImages::new(line.clone())), app.cx.executor());
        let preferences = tempfile::tempdir().unwrap();
        let count = UnansweredCount::default();
        let grouped = Rc::new(Cell::new(false));
        let offsets = Rc::new(RefCell::new(Vec::new()));
        let commands = Rc::new(RefCell::new(Vec::new()));
        let details = TestDetails::default();
        let (settling, ui, slot, counter, opening) = app.cx.update(|cx| {
            focus::bind_keys(cx);
            let counter = ViewWorkCounter::install(cx);
            let settling = Settling::install(cx, line.clone());
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            let selection = cx.new(|_| AlbumGridSelection::default());
            let sort_preferences = BrowseSortPreferences::new(preferences.path());
            let sort = sort_preferences.read::<BridgeSortField>().unwrap();
            let (slot, list) = BrowseListSlot::new(
                sort_preferences,
                sort,
                {
                    let library = library.clone();
                    let grouped = grouped.clone();
                    move |sort| library.album_list(sort, AlbumGrouping { by_artist: grouped.get() })
                },
                |row: &BridgeAlbumAppearance| row.album.id.clone(),
                count.clone(),
                |error| panic!("{error}"),
                cx,
            );
            slot.update(cx, |slot, cx| slot.show(cx));
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(GpuiAppearance::default(), WindowAppearance::Light),
                cx,
            );
            let strings = cx.new(|_| {
                Strings::new(
                    LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
                        .resolve(),
                    MessageBugs::new(|detail| panic!("{detail}")),
                )
            });
            let drag = Rc::new(DragSession::default());
            let look = AlbumGridLook::new(images.clone(), strings.clone(), theme.clone());
            let unanswered = count.clone();
            let scrolled = offsets.clone();
            let picked = commands.clone();
            let asked = details.clone();
            let closes = ui.clone();
            let opening = {
                let library = library.clone();
                let ui = ui.clone();
                let slot = slot.clone();
                cx.open_window(Default::default(), move |window, cx| {
                    let root = cx.focus_handle();
                    let stack = cx.new(|cx| {
                        Presentations::new(root.clone(), theme, strings, true, window, cx)
                    });
                    let menus = stack.clone();
                    let stores =
                        AlbumGridStores::new(list, slot, selection, ui, drag, stack.clone());
                    let grid = cx.new(|cx| {
                        let host = AlbumGridHost::new(
                            move |command, _, _| picked.borrow_mut().push(command),
                            move |album, _, cx| asked.build(album, &closes, &menus, cx),
                            |error| panic!("{error}"),
                        );
                        GpuiAlbumGrid::new(stores, look, library, unanswered, host, window, cx)
                    });
                    cx.new(|cx| {
                        cx.subscribe(&grid, move |_, _, event: &AlbumGridScrolled, _| {
                            scrolled.borrow_mut().push(event.0);
                        })
                        .detach();
                        GridHost { root, grid, stack }
                    })
                })
            };
            (settling, ui, slot, counter, opening)
        });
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
            grid,
            line,
            listing,
            settling,
            count,
            images,
            ui,
            grouped,
            slot,
            offsets,
            commands,
            details,
            counter,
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
        self.window.resize(size(px(WIDTH), px(height)));
        self.settle();
    }

    /// Resize the grid's window to `width` and stop at its first draw, before
    /// any frame of a motion.
    pub(crate) fn resize_to_first_draw(&mut self, width: f32) {
        self.window.resize(size(px(width), px(HEIGHT)));
        self.app.cx.run_until_parked();
    }

    /// Hand the grid the answers it waits for, and draw each, before any frame
    /// of a motion.
    pub(crate) fn answer_before_any_frame(&mut self) {
        self.app.cx.run_until_parked();
        while self.line.hand_on_next() {
            self.app.cx.run_until_parked();
        }
    }

    /// Show the window's next frame, a sixtieth of a second after the one
    /// before.
    pub(crate) fn frame(&mut self) {
        self.app.cx.executor().advance_clock(FRAME);
        self.window.visual.update(|window, cx| {
            let callbacks = window.simulate_next_frame(cx);
            ViewWorkCounter::callbacks(window, cx, callbacks);
        });
        self.app.cx.run_until_parked();
    }

    /// Let longer than any spring takes pass, with no frame drawn.
    pub(crate) fn pass_the_springs(&mut self) {
        self.app.cx.executor().advance_clock(FRAME * MOTION_FRAMES);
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
        (0..MOTION_FRAMES)
            .map(|_| {
                self.frame();
                self.covered(controls)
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

    /// Tell the grid whether the side pane is open beside it.
    pub(crate) fn set_side_pane_open(&mut self, open: bool) {
        self.grid.update(&mut self.app.cx, |grid, _| grid.set_side_pane_open(open));
    }

    /// The album whose detail the app is to show.
    pub(crate) fn open_album(&self) -> Option<String> {
        self.read(|cx| self.ui.read(cx).album_request().map(|request| request.album_id))
    }

    /// Leave each detail built from now on with its album to read.
    pub(crate) fn hold_details(&self) {
        self.details.unread.set(true);
    }

    /// The detail of `album` reads it.
    pub(crate) fn read_detail(&mut self, album: &str) {
        self.app.cx.update(|cx| {
            self.details.newest(album, cx).update(cx, |detail, cx| {
                detail.height = Some(px(DETAIL_HEIGHT));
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
        self.grouped.set(grouped);
        let slot = self.slot.clone();
        self.app.cx.update(|cx| slot.update(cx, |slot, cx| slot.reload(cx)));
        self.settle();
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
        let tree = self.window.tree();
        let elements: Vec<_> =
            ids.iter().map(|id| (format!("{:?}", gpui::ElementId::from(*id)), *id)).collect();
        let mut read = Vec::new();
        let mut next = vec![&tree["root"]];
        while let Some(id) = next.pop() {
            let node = &tree["nodes"][id.as_str().expect("a node's ID")];
            let found = elements.iter().find(|(element, _)| node["element_id"] == element.as_str());
            read.extend(found.map(|(_, id)| *id));
            if let Some(children) = node["children"].as_array() {
                next.extend(children.iter().rev());
            }
        }
        read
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
