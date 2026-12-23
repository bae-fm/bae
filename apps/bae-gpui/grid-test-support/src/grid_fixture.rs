//! The album grid in a test window, over a fake library's reads.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_album_grid::{AlbumGridLook, AlbumGridScrolled, AlbumGridStores, GpuiAlbumGrid};
use bae_gpui_app_host::FakeApp;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearance,
    browse_sort_preferences::BrowseSortPreferences,
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows, BridgeCreditLine,
    BridgeCreditedName, BridgeLibraryBrowseSection, BridgeSortField,
};
use bae_gpui_bae_kit_services::{
    AlbumBrowseReads, AlbumGridSelection, AlbumGrouping, BrowseListSlot, ImageStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeAlbumBrowse, FakeBridgeHost, FakeImages, OwedAnswers};
use bae_gpui_services::{drag_payload::DragSession, ui_store::UiStore};
use bae_gpui_test_support::Settling;
use gpui::{
    px, size, AppContext, Context, Entity, IntoElement, ParentElement, Pixels, Render, Styled,
    WindowAppearance, WindowHandle,
};
use tempfile::TempDir;

/// An album of the test library, credited to `artists`.
pub(crate) fn album(number: usize, artist: &str) -> BridgeAlbumAppearance {
    let line = BridgeCreditLine {
        names: vec![BridgeCreditedName { name: artist.into(), join: None, link: None }],
    };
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

struct GridHost {
    grid: Entity<GpuiAlbumGrid<FakeImages>>,
}

impl Render for GridHost {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let _ = (window, cx);
        gpui::div().size_full().child(self.grid.clone())
    }
}

pub(crate) struct GridFixture {
    app: FakeApp,
    host: WindowHandle<GridHost>,
    pub(crate) window: HarnessWindow,
    pub(crate) line: OwedAnswers,
    settling: Settling,
    count: UnansweredCount,
    images: ImageStore<FakeImages>,
    pub(crate) ui: Entity<UiStore>,
    pub(crate) selection: Entity<AlbumGridSelection>,
    grouped: Rc<Cell<bool>>,
    reload: Box<dyn Fn(&mut gpui::App)>,
    pub(crate) offsets: Rc<RefCell<Vec<Pixels>>>,
    _preferences: TempDir,
}

/// The view the tests draw the grid in.
pub(crate) const WIDTH: f32 = 800.;
pub(crate) const HEIGHT: f32 = 600.;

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
        let line = OwedAnswers::default();
        let flat = albums.flat.clone();
        let grouped_rows: Vec<_> =
            albums.groups.iter().flat_map(|(_, albums)| albums.clone()).collect();
        let mut reads = FakeAlbumBrowse::new(
            line.clone(),
            move |list| {
                let BridgeAlbumsList::AlbumGrid { group_by_artist, .. } = list else {
                    panic!("the grid reads only its own list")
                };
                let rows = if group_by_artist { grouped_rows.clone() } else { flat.clone() };
                BridgeAlbumsListRows::Albums { rows }
            },
            albums.sections(),
        );
        reads.range = range;
        let reads = Rc::new(reads);
        let images = ImageStore::new(Arc::new(FakeImages::new(line.clone())), app.cx.executor());
        let preferences = tempfile::tempdir().unwrap();
        let count = UnansweredCount::default();
        let grouped = Rc::new(Cell::new(false));
        let offsets = Rc::new(RefCell::new(Vec::new()));
        let (settling, ui, selection, reload, opening) = app.cx.update(|cx| {
            let settling = Settling::install(cx, line.clone());
            let ui = cx.new(UiStore::new);
            let selection = cx.new(|_| AlbumGridSelection::default());
            let sort_preferences = BrowseSortPreferences::new(preferences.path());
            let sort = sort_preferences.read::<BridgeSortField>().unwrap();
            let (slot, list) = BrowseListSlot::new(
                sort_preferences,
                sort,
                {
                    let reads = reads.clone();
                    let grouped = grouped.clone();
                    move |sort| reads.album_grid(sort, AlbumGrouping { by_artist: grouped.get() })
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
            let stores = AlbumGridStores::new(
                list,
                slot.clone(),
                selection.clone(),
                ui.clone(),
                Rc::new(DragSession::default()),
            );
            let look =
                AlbumGridLook::new(images.clone(), strings, theme);
            let unanswered = count.clone();
            let scrolled = offsets.clone();
            let opening = {
                let reads = reads.clone();
                cx.open_window(Default::default(), move |window, cx| {
                    let grid = cx.new(|cx| {
                        let on_cancel_error = |error| panic!("{error}");
                        GpuiAlbumGrid::new(
                            stores,
                            look,
                            reads,
                            unanswered,
                            on_cancel_error,
                            window,
                            cx,
                        )
                    });
                    cx.new(|cx| {
                        cx.subscribe(&grid, move |_, _, event: &AlbumGridScrolled, _| {
                            scrolled.borrow_mut().push(event.0);
                        })
                        .detach();
                        GridHost { grid }
                    })
                })
            };
            let reload: Box<dyn Fn(&mut gpui::App)> =
                Box::new(move |cx| slot.update(cx, |slot, cx| slot.reload(cx)));
            (settling, ui, selection, reload, opening)
        });
        app.cx.run_until_parked();
        let host = opening.await.unwrap();
        let mut window = HarnessWindow::new(host.into(), &app.cx);
        window.resize(size(px(WIDTH), px(HEIGHT)));
        window.scale(1.);
        let fixture = Self {
            app,
            host,
            window,
            line,
            settling,
            count,
            images,
            ui,
            selection,
            grouped,
            reload,
            offsets,
            _preferences: preferences,
        };
        fixture.settle();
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

    /// Turn grouping by artist on or off, as the library's heading does.
    pub(crate) fn group_by_artist(&mut self, grouped: bool) {
        self.grouped.set(grouped);
        self.app.cx.update(|cx| (self.reload)(cx));
        self.settle();
    }

    /// Start counting the work the test's windows do.
    pub(crate) fn count_work(&self) -> ViewWorkCounter {
        self.app.cx.update(ViewWorkCounter::install)
    }

    /// Scroll `points` down the grid with the wheel.
    pub(crate) fn scroll(&mut self, points: f32) {
        self.window.visual.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(WIDTH / 2.), px(HEIGHT / 2.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-points))),
            ..Default::default()
        });
        self.settle();
    }

    pub(crate) fn bounds(&mut self, id: &'static str) -> Option<gpui::Bounds<Pixels>> {
        self.window.visual.debug_bounds(id)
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

    pub(crate) fn picked(&self) -> Vec<String> {
        self.app.cx.read(|cx| self.selection.read(cx).ids().iter().cloned().collect())
    }

    pub(crate) fn read<T>(&self, read: impl FnOnce(&gpui::App) -> T) -> T {
        self.app.cx.read(read)
    }

    pub(crate) fn finish(mut self) {
        let _ = self.host;
        self.window.visual.update(|window, _| window.remove_window());
        self.settle();
        drop(self.reload);
        self.app.finish();
    }
}
