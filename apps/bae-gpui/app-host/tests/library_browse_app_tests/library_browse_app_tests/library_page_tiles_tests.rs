use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, ThemeSpace},
    BridgeAlbum, BridgeAlbumAppearance, BridgeCreditLine, BridgeCreditedName, BridgeError,
    BridgeErrorCategory, BridgePictureFit, BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_views::{control::Control, focus, view_work_counter::ViewWorkCounter};
use bae_gpui_fake_core::{FakeBridgeHost, FakeImages};
use bae_gpui_library_browse::{GpuiArtistAlbumGrid, GpuiArtistAlbumTile};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, AnyElement, AppContext, Context, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, SharedString, Styled, TestAppContext, Window, WindowAppearance,
    WindowHandle,
};

use crate::{
    pictures::{cover, png},
    test_strings, FakeApp,
};

const CALL: &str = "fetch_library_image_bytes";

/// A window of the grid over `albums` and then `unread` albums not read yet, at
/// the window's width.
struct Tiles {
    albums: Vec<BridgeAlbumAppearance>,
    unread: usize,
    images: ImageStore<FakeImages>,
    strings: Strings,
    root: FocusHandle,
    opened: Rc<RefCell<Vec<String>>>,
}

impl Render for Tiles {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let grid = GpuiArtistAlbumGrid::new(window.viewport_size().width);
        let mut rows: Vec<AnyElement> = Vec::new();
        let count = self.albums.len() + self.unread;
        for row in 0..grid.rows(count) {
            let cells = grid.row(row, count, |position| {
                let entry = self.albums.get(position)?;
                let id = SharedString::from(entry.album.id.clone());
                let focus = focus::kept_focus(id.clone(), window, cx);
                let tile = GpuiArtistAlbumTile {
                    control: Control::new(
                        id.clone(),
                        GpuiArtistAlbumTile::name(entry, &self.strings),
                        &focus,
                    ),
                    entry,
                    theme,
                };
                let opened = self.opened.clone();
                Some(tile.load(
                    grid.widest_tile(),
                    BridgePictureTurn::Visible,
                    &self.images,
                    &self.strings,
                    move |_, _| opened.borrow_mut().push(id.to_string()),
                    window,
                    cx,
                ))
            });
            rows.push(
                div()
                    .w_full()
                    .debug_selector(move || format!("row-{row}"))
                    .child(cells)
                    .into_any_element(),
            );
        }
        let column = div().w_full().flex().flex_col().gap(ThemeSpace::GROUP).children(rows);
        ViewWorkCounter::root(focus::window_root(div().size_full().child(column), &self.root), cx)
    }
}

struct TilesTest {
    app: FakeApp,
    window: WindowHandle<Tiles>,
    input: HarnessWindow,
    images: ImageStore<FakeImages>,
    fake: Arc<FakeImages>,
    opened: Rc<RefCell<Vec<String>>>,
    settling: Settling,
    counter: ViewWorkCounter,
}

impl TilesTest {
    /// An empty window of the test's size. [`Self::show`] mounts the albums,
    /// so that no cover is asked for at another width.
    async fn open() -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        app.settle().unwrap();
        let fake = Arc::new(FakeImages::new(app.host.line.clone()));
        let images = ImageStore::new(fake.clone(), app.cx.executor());
        let (counter, settling) = app.cx.update(|cx| {
            (ViewWorkCounter::install(cx), Settling::install(cx, app.host.line.clone()))
        });
        let opened = Rc::<RefCell<Vec<String>>>::default();
        let seen = opened.clone();
        let shown = images.clone();
        let opening = app.cx.update(|cx| {
            cx.open_window(Default::default(), move |_, cx| {
                cx.new(|cx| Tiles {
                    albums: Vec::new(),
                    unread: 0,
                    images: shown,
                    strings: test_strings::english(),
                    root: cx.focus_handle(),
                    opened: seen,
                })
            })
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.set_viewport();
        input.visual.update(|window, _| window.activate_window());
        let test = Self { app, window, input, images, fake, opened, settling, counter };
        test.settle();
        test
    }

    /// Settles the window, with each cover asked for decoded.
    fn settle(&self) {
        self.settling.wait(&self.app.cx, |_| self.images.unanswered_images()).unwrap();
    }

    fn show(&mut self, albums: Vec<BridgeAlbumAppearance>) {
        self.app
            .cx
            .update(|cx| {
                self.window.update(cx, |tiles, _, cx| {
                    tiles.albums = albums;
                    cx.notify();
                })
            })
            .unwrap();
        self.settle();
    }

    /// Shows one album's tile over one unread album's place, each `width` wide,
    /// and returns the heights of the two.
    fn tile_and_place_heights(&mut self, width: Pixels) -> (Pixels, Pixels) {
        self.input.resize(size(width, px(600.)));
        self.app.cx.update(|cx| self.window.update(cx, |tiles, _, _| tiles.unread = 1)).unwrap();
        self.show(vec![album(1, Some("Mara Quill"), Some(1990))]);
        let mut height = |row| self.input.visual.debug_bounds(row).unwrap().size.height;
        (height("row-0"), height("row-1"))
    }

    /// Runs `input` on the settled window, settles it again and checks the work
    /// against `budget`.
    fn counted(&mut self, budget: WorkBudget, input: impl FnOnce(&mut HarnessWindow)) {
        self.settle();
        self.counter.take();
        input(&mut self.input);
        self.settle();
        budget.check(&self.counter.take()).unwrap_or_else(|error| panic!("{error}"));
    }

    fn image_reads(&self) -> usize {
        self.app.host.line.call_count(CALL)
    }

    fn opened(&self) -> Vec<String> {
        std::mem::take(&mut self.opened.borrow_mut())
    }

    fn button_names(&mut self) -> Vec<String> {
        self.button_texts("label")
    }

    fn button_descriptions(&mut self) -> Vec<String> {
        self.button_texts("description")
    }

    /// The accessibility `field` of each button that has it, sorted.
    fn button_texts(&mut self, field: &str) -> Vec<String> {
        self.input.activate_accessibility();
        self.settle();
        let tree = self.input.tree();
        let mut texts: Vec<String> = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|node| node["aria"]["role"] == "Button")
            .filter_map(|node| node["aria"][field].as_str().map(str::to_owned))
            .collect();
        texts.sort();
        texts
    }

    fn finish(mut self) {
        self.input.visual.update(|window, _| window.remove_window());
        self.settle();
        self.app.finish();
    }
}

pub(super) fn album(
    number: usize,
    artist: Option<&str>,
    year: Option<i32>,
) -> BridgeAlbumAppearance {
    let line = artist.map(|artist| BridgeCreditLine {
        names: vec![BridgeCreditedName { name: artist.into(), join: None, link: None }],
    });
    BridgeAlbumAppearance {
        album: BridgeAlbum {
            id: format!("album-{number}"),
            title: format!("Album {number}"),
            year,
            is_compilation: false,
            artist_line: line.clone().unwrap_or(BridgeCreditLine { names: Vec::new() }),
            primary_release_id: format!("release-{number}"),
            cover: None,
        },
        primary_release_unplayable: false,
        display_artist_line: line,
    }
}

fn with_cover(mut entry: BridgeAlbumAppearance) -> BridgeAlbumAppearance {
    let ImageContent::Picture(source) = cover(&entry.album.id, "1") else {
        panic!("a cover is a picture");
    };
    let bae_gpui_bae_kit::BridgeCoverImageSource::Library { image } = source else {
        panic!("a cover is a library picture");
    };
    entry.album.cover = Some(image);
    entry
}

#[test]
fn columns_and_widest_tile_follow_the_width() {
    // Five tiles of 140 points and four gaps take 748 points.
    let under = GpuiArtistAlbumGrid::new(px(747.));
    assert_eq!(under.columns(), 4);
    assert_eq!(under.widest_tile(), px(178.));
    let over = GpuiArtistAlbumGrid::new(px(749.));
    assert_eq!(over.columns(), 5);
    assert_eq!(over.widest_tile(), px(170.4));
    let narrow = GpuiArtistAlbumGrid::new(px(100.));
    assert_eq!(narrow.columns(), 1);
    assert_eq!(narrow.widest_tile(), px(292.));
}

#[test]
fn rows_cover_their_albums() {
    let grid = GpuiArtistAlbumGrid::new(px(800.));
    assert_eq!(grid.rows(10), 2);
    assert_eq!(grid.positions(0..2, 10), 0..10);
    assert_eq!(grid.rows(6), 2);
    assert_eq!(grid.positions(1..2, 6), 5..6);
    assert_eq!(grid.positions(0..3, 6), 0..6);
    assert_eq!(grid.rows(0), 0);
    assert_eq!(grid.positions(0..1, 0), 0..0);
}

#[gpui::test]
async fn a_resize_within_one_column_count_decodes_no_cover_again(_cx: &mut TestAppContext) {
    let mut test = TilesTest::open().await;
    let albums: Vec<_> =
        (1..=6).map(|number| with_cover(album(number, None, Some(1990)))).collect();
    // The decode sides of five columns and of four.
    for entry in &albums {
        let source = cover(&entry.album.id, "1");
        for pixels in [170, 178] {
            test.fake.answer_image(&source, pixels, BridgePictureFit::Cover, Ok(Some(png())));
        }
    }
    test.show(albums);
    assert_eq!(test.image_reads(), 6);
    let cover_width = |test: &mut TilesTest| -> Pixels {
        test.input.visual.debug_bounds("album-1").unwrap().size.width
    };
    let before = cover_width(&mut test);
    for width in [850., 760.] {
        test.counted(WorkBudget::resize("Resize within one column count"), |window| {
            window.resize(size(px(width), px(600.)))
        });
        assert_eq!(test.image_reads(), 6);
    }
    assert_ne!(cover_width(&mut test), before);
    test.counted(
        WorkBudget::discrete("Resize across a column count")
            .allow_draws(7, "The resize draws once, and each of six new covers once"),
        |window| window.resize(size(px(700.), px(600.))),
    );
    assert_eq!(test.image_reads(), 12);
    test.finish();
}

#[gpui::test]
async fn a_press_on_a_tile_runs_its_action_once(_cx: &mut TestAppContext) {
    let mut test = TilesTest::open().await;
    test.show(vec![album(1, Some("Mara Quill"), Some(1990))]);
    test.counted(WorkBudget::discrete("Click a tile"), |window| window.click("album-1"));
    assert_eq!(test.opened(), ["album-1"]);
    test.counted(WorkBudget::discrete("Press Enter on a tile"), |window| window.shortcut("enter"));
    assert_eq!(test.opened(), ["album-1"]);
    test.counted(WorkBudget::discrete("Press Space on a tile"), HarnessWindow::press_space);
    assert_eq!(test.opened(), ["album-1"]);
    test.finish();
}

#[gpui::test]
async fn an_unplayable_tile_still_runs_its_action(_cx: &mut TestAppContext) {
    let mut test = TilesTest::open().await;
    let unplayable = BridgeAlbumAppearance {
        primary_release_unplayable: true,
        ..album(1, Some("Mara Quill"), Some(1990))
    };
    test.show(vec![unplayable]);
    assert_eq!(test.button_names(), ["Album 1, Mara Quill, 1990"]);
    assert_eq!(test.button_descriptions(), ["Not on this device"]);
    test.counted(WorkBudget::discrete("Click an unplayable tile"), |window| {
        window.click("album-1")
    });
    assert_eq!(test.opened(), ["album-1"]);
    test.finish();
}

#[gpui::test]
async fn a_tile_joins_its_artists_and_year(_cx: &mut TestAppContext) {
    let mut test = TilesTest::open().await;
    test.show(vec![
        album(1, Some("Mara Quill"), Some(1990)),
        album(2, None, Some(1990)),
        album(3, Some("Mara Quill"), None),
        album(4, None, None),
    ]);
    assert_eq!(
        test.button_names(),
        ["Album 1, Mara Quill, 1990", "Album 2, 1990", "Album 3, Mara Quill", "Album 4"]
    );
    let persian = test_strings::strings_in("fa");
    assert!(GpuiArtistAlbumTile::name(&album(2, None, Some(1990)), &persian).contains("۱۹۹۰"));
    // A tile with neither keeps the line's height.
    let height = |test: &mut TilesTest, id| test.input.visual.debug_bounds(id).unwrap().size.height;
    assert_eq!(height(&mut test, "album-4"), height(&mut test, "album-1"));
    test.finish();
}

#[gpui::test]
async fn an_unread_tile_is_as_tall_as_its_tile(_cx: &mut TestAppContext) {
    let mut test = TilesTest::open().await;
    let (tile, place) = test.tile_and_place_heights(px(140.));
    assert_eq!(place, tile);
    test.finish();
}

#[gpui::test]
async fn an_unread_wide_tile_is_as_tall_as_its_tile(_cx: &mut TestAppContext) {
    let mut test = TilesTest::open().await;
    let (tile, place) = test.tile_and_place_heights(px(178.));
    assert_eq!(place, tile);
    test.finish();
}

#[gpui::test]
async fn a_failed_cover_retries_without_opening_the_album(_cx: &mut TestAppContext) {
    let mut test = TilesTest::open().await;
    let entry = with_cover(album(1, None, None));
    let source = cover("album-1", "1");
    let refused = || Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "503"));
    test.fake.answer_image(&source, 170, BridgePictureFit::Cover, refused());
    test.show(vec![entry]);
    assert_eq!(test.image_reads(), 1);
    assert_eq!(test.button_descriptions(), ["Could not load the image. Click to try again."]);
    test.counted(
        WorkBudget::discrete("Click Retry on a tile")
            .allow_draws(3, "The second refusal changes the visible answer"),
        |window| window.click("artwork-retry"),
    );
    assert_eq!(test.image_reads(), 2);
    test.fake.answer_image(&source, 170, BridgePictureFit::Cover, Ok(Some(png())));
    test.counted(
        WorkBudget::discrete("Press Enter on Retry")
            .allow_draws(3, "The picture changes the visible answer"),
        |window| window.shortcut("enter"),
    );
    assert_eq!(test.image_reads(), 3);
    assert!(test.opened().is_empty());
    test.finish();
}
