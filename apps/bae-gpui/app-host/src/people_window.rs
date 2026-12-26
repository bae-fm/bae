//! A window of the artists or composers view over a fake library, under a heading's Back and the
//! page's scroll list.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui::MainWindow;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{GpuiWindowTheme, ThemeSize},
    BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows, BridgeArtistSummary,
    BridgeComposerSummary, BridgeCountLabel, BridgeError, BridgeImageRef, BridgeLibraryImageType,
    BridgePictureFit, BridgeSortDirection, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, Library, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus, shot_elements::shown_text, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_fake_core::{
    fake_config, FakeAlbumListing, FakeBridgeHost, FakeImages, FakeLibrary, OwedAnswers,
};
use bae_gpui_library_browse::{
    BrowseSummaryDisplay, GpuiLibraryPeople, LibraryPeopleHost, LibraryPeopleLook,
    LibraryPeopleStores,
};
use bae_gpui_library_kit::{BrowseLists, GpuiLibraryRow, LibraryBrowseSession};
use bae_gpui_page_heading::{GpuiLibraryBack, LibraryPageScrolls};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, header_collapse::HeaderCollapse, ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, AnyView, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, Modifiers, ParentElement, Pixels, Point, Render, Size, Styled, TestAppContext,
    Window, WindowHandle,
};
use serde_json::Value;

use crate::{
    pictures::{cover, png},
    test_strings,
};

/// The window's size, at a scale of one: the size the main window opens at.
pub const SIZE: Size<Pixels> = MainWindow::DEFAULT_SIZE;
/// The room above the view, which Back takes while there is somewhere to go back to.
const HEADING: f32 = 40.;

/// The artists and composers the fake library lists, and its albums.
#[derive(Clone, Default)]
pub struct Listed {
    pub artists: Vec<BridgeArtistSummary>,
    pub composers: Vec<BridgeComposerSummary>,
    pub albums: Vec<BridgeAlbumAppearance>,
}

impl Listed {
    pub fn rows(self) -> impl Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync + 'static {
        move |list| match list {
            BridgeAlbumsList::AlbumGrid { .. } => {
                BridgeAlbumsListRows::Albums { rows: self.albums.clone() }
            }
            BridgeAlbumsList::Artists { sort } => {
                let mut rows = self.artists.clone();
                if sort
                    .first()
                    .is_some_and(|sort| sort.direction == BridgeSortDirection::Descending)
                {
                    rows.reverse();
                }
                BridgeAlbumsListRows::Artists { rows }
            }
            BridgeAlbumsList::Composers { .. } => {
                BridgeAlbumsListRows::Composers { rows: self.composers.clone() }
            }
        }
    }
}

/// `count` artists, *Artist 000* and on, each with no picture.
pub fn artists(count: usize) -> Vec<BridgeArtistSummary> {
    (0..count)
        .map(|number| BridgeArtistSummary {
            person_id: format!("artist-{number}"),
            name: format!("Artist {number:03}"),
            count_line: BridgeCountLabel { key: "core.count.album".into(), count: 1 },
            image: None,
        })
        .collect()
}

/// `count` composers, *Composer 000* and on, each with no picture.
pub fn composers(count: usize) -> Vec<BridgeComposerSummary> {
    (0..count)
        .map(|number| BridgeComposerSummary {
            person_id: format!("composer-{number}"),
            name: format!("Composer {number:03}"),
            count_line: BridgeCountLabel { key: "core.count.work".into(), count: 1 },
            image: None,
        })
        .collect()
}

pub fn picture(person_id: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: person_id.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

/// The page the view builds for a picked person, in place of the person page.
struct PickedPage {
    person_id: String,
}

impl Render for PickedPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div()
            .size_full()
            .debug_selector(|| "picked-page".into())
            .child(shown_text(format!("Page of {}", self.person_id), cx))
    }
}

struct Host {
    back: Entity<GpuiLibraryBack>,
    view: Option<AnyView>,
    root: FocusHandle,
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let column = div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_none().h(px(HEADING)).child(self.back.clone()))
            .children(self.view.clone().map(|view| div().flex_1().min_h_0().child(view)));
        ViewWorkCounter::root(focus::window_root(column, &self.root), cx)
    }
}

/// The window, its fake library and the library's session.
pub struct PeopleWindow {
    pub line: OwedAnswers,
    pub listing: FakeAlbumListing,
    pub session: Entity<LibraryBrowseSession>,
    pub input: HarnessWindow,
    pub counter: ViewWorkCounter,
    /// How collapsed the heading is, from 0 to 1.
    pub collapse: Rc<RefCell<HeaderCollapse>>,
    /// The person of each page the view built.
    pub built: Rc<RefCell<Vec<String>>>,
    cx: TestAppContext,
    window: WindowHandle<Host>,
    ui: Entity<UiStore>,
    images: ImageStore<FakeImages>,
    pub fake_images: Arc<FakeImages>,
    scrolls: Entity<LibraryPageScrolls>,
    settling: Settling,
    count: UnansweredCount,
    _settings: tempfile::TempDir,
}

impl PeopleWindow {
    /// An empty window over a library that lists `listed`. [`Self::show`] mounts a view.
    pub async fn open(listed: Listed, cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::empty_device();
        let line = host.line.clone();
        let fake = FakeLibrary::new("library-1");
        fake.browse.listing.change(listed.rows(), Vec::new());
        let listing = fake.browse.listing.clone();
        let handle = host.prepared(Arc::new(fake)).open(false).unwrap();
        let library = Rc::new(Library::new(
            handle.clone(),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
        ));
        let count = UnansweredCount::default();
        let settings = crate::settings_directory();
        let (counter, settling) = cx.update(|cx| {
            focus::bind_keys(cx);
            cx.set_reduce_motion(true);
            (ViewWorkCounter::install(cx), Settling::install(cx, line.clone()))
        });
        let fake_images = Arc::new(FakeImages::new(line.clone()));
        let images = ImageStore::new(fake_images.clone(), cx.executor());
        let collapse = Rc::<RefCell<HeaderCollapse>>::default();
        let (ui, session, scrolls) = cx.update(|cx| {
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            let report = |operation: &'static str, error: &BridgeError, _: &mut gpui::App| {
                panic!("{operation}: {error}")
            };
            let cancel_failed = |operation, error: &BridgeError| panic!("{operation}: {error}");
            let lists = BrowseLists::new(
                library.clone(),
                BrowseSortPreferences::new(settings.path()),
                &count,
                report,
                cancel_failed,
                cx,
            );
            // A first read that fails is only logged.
            let session = LibraryBrowseSession::new(
                library.clone(),
                lists,
                ui.clone(),
                count.clone(),
                report,
                |_, _| {},
                cx,
            );
            let shared = collapse.clone();
            let scrolls = cx.new(|_| LibraryPageScrolls::new(shared));
            (ui, session, scrolls)
        });
        let opening = cx.update(|cx| {
            let (session, ui, count) = (session.clone(), ui.clone(), count.clone());
            let library = library.clone();
            cx.open_window(Default::default(), move |window, cx| {
                let theme = GpuiWindowTheme::fixed(crate::stage::theme(), cx);
                let strings = test_strings::english().into_entity(cx);
                cx.new(|cx| {
                    let back = cx.new(|cx| {
                        GpuiLibraryBack::new(
                            &library,
                            session,
                            ui,
                            strings,
                            theme,
                            count,
                            |operation, error, _| panic!("{operation}: {error}"),
                            |operation, error| panic!("{operation}: {error}"),
                            cx,
                        )
                    });
                    let root = cx.focus_handle();
                    window.focus(&root, cx);
                    Host { back, view: None, root }
                })
            })
        });
        cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), cx);
        input.resize(SIZE);
        input.scale(1.);
        input.visual.update(|window, _| window.activate_window());
        let test = Self {
            line,
            listing,
            session,
            input,
            counter,
            collapse,
            built: Rc::default(),
            cx: cx.clone(),
            window,
            ui,
            images,
            fake_images,
            scrolls,
            settling,
            count,
            _settings: settings,
        };
        test.settle();
        test
    }

    pub fn settle(&self) {
        self.settling
            .wait(&self.cx, |_| self.count.value() + self.images.unanswered_images())
            .unwrap();
    }

    /// Mount a new view of `Row`'s people in place of the one before it, as the Library does
    /// when its mode changes.
    pub fn show<Row: BrowseSummaryDisplay>(&mut self) {
        self.mount::<Row>();
        self.settle();
    }

    /// [`Self::show`] without waiting for the view's reads.
    pub fn mount<Row: BrowseSummaryDisplay>(&mut self) {
        let (session, ui, scrolls) = (self.session.clone(), self.ui.clone(), self.scrolls.clone());
        let images = self.images.clone();
        let built = self.built.clone();
        let window = self.window;
        self.cx
            .update(|cx| {
                ui.update(cx, |ui, cx| ui.set_library_browser_mode(Row::MODE, cx));
                window.update(cx, |host, window, cx| {
                    let theme = GpuiWindowTheme::fixed(crate::stage::theme(), cx);
                    let strings = test_strings::english().into_entity(cx);
                    let config = cx.new(|_| fake_config("library-1"));
                    let root = host.root.clone();
                    let stack = cx.new(|cx| {
                        Presentations::new(root, theme.clone(), strings.clone(), false, window, cx)
                    });
                    let view = cx.new(|cx| {
                        GpuiLibraryPeople::<Row>::new(
                            LibraryPeopleStores::new(session, ui, config, scrolls, stack),
                            LibraryPeopleLook::new(images, strings, theme),
                            LibraryPeopleHost::new(
                                move |person_id, _, cx| {
                                    built.borrow_mut().push(person_id.to_owned());
                                    let person_id = person_id.to_owned();
                                    cx.new(|_| PickedPage { person_id }).into()
                                },
                                |_, _| {},
                            ),
                            window,
                            cx,
                        )
                    });
                    host.view = Some(view.into());
                    cx.notify();
                })
            })
            .unwrap();
    }

    /// Take the view out of the window, as the Library does when it shows something else.
    pub fn hide(&mut self) {
        let window = self.window;
        self.cx
            .update(|cx| {
                window.update(cx, |host, _, cx| {
                    host.view = None;
                    cx.notify();
                })
            })
            .unwrap();
        self.settle();
    }

    /// Change the session's state without waiting for what follows.
    pub fn begin(&mut self, change: impl FnOnce(&mut gpui::App)) {
        self.cx.update(change);
        self.cx.run_until_parked();
    }

    /// Change what the test holds or the session's state, then settle.
    pub fn update<R>(&mut self, change: impl FnOnce(&mut gpui::App) -> R) -> R {
        let result = self.cx.update(change);
        self.settle();
        result
    }

    pub fn read<R>(&self, read: impl FnOnce(&gpui::App) -> R) -> R {
        self.cx.update(|cx| read(cx))
    }

    pub fn wait_for_read(&self) {
        self.cx.run_until_parked();
    }

    /// The middle of the list's column, over its rows.
    pub fn over_the_list() -> Point<Pixels> {
        point(px(100.), px(HEADING + 200.))
    }

    /// Turn the wheel over the list by `lines`, negative to scroll down.
    pub fn wheel(&mut self, lines: f32) {
        self.input.wheel(Self::over_the_list(), point(0., lines));
        self.settle();
    }

    /// The names the window paints that start with `prefix`, in the order it paints them.
    pub fn painted(&mut self, prefix: &str) -> Vec<String> {
        self.input.painted_words().into_iter().filter(|words| words.starts_with(prefix)).collect()
    }

    /// The middle of the button named `name`.
    pub fn middle(&mut self, name: &str) -> Point<Pixels> {
        self.input
            .painted_elements()
            .into_iter()
            .find(|(role, label, _)| {
                *role == bae_gpui_bae_kit_views::shot_elements::Role::Button && label == name
            })
            .unwrap_or_else(|| panic!("no button is named {name}"))
            .2
            .center()
    }

    pub fn click(&mut self, at: Point<Pixels>) {
        self.input.visual.simulate_click(at, Modifiers::none());
        self.settle();
    }

    /// Click the button named `name` and check the work it takes against `budget`.
    pub fn click_within(&mut self, name: &str, budget: WorkBudget) {
        let at = self.middle(name);
        self.counter.take();
        self.click(at);
        budget.check(&self.counter.take()).unwrap_or_else(|error| panic!("{error}"));
    }

    /// The nodes of the accessibility tree, in the order a screen reader reads them.
    pub fn tree(&mut self) -> Vec<Value> {
        self.input.activate_accessibility();
        self.settle();
        self.input.read_in_order()
    }

    /// The arguments of each call of `name` so far.
    pub fn calls(&self, name: &str) -> Vec<String> {
        self.line.arguments(name)
    }

    /// The first and last positions of each report of the rows in view.
    pub fn reports(&self) -> Vec<(usize, usize)> {
        self.calls("albums_list_view.set_visible")
            .iter()
            .map(|arguments| {
                let mut places = arguments.split(", ");
                let mut place = || places.next().expect("a first and a last").parse().unwrap();
                (place(), place())
            })
            .collect()
    }

    /// Answer the picture of each of `people`, at the size a row decodes it.
    pub fn answer_pictures(&self, people: &[BridgeArtistSummary]) {
        let pixels = ImageStore::<FakeImages>::pixel_width(ThemeSize::ROW_ARTWORK.into(), 1.);
        for person in people {
            let content: ImageContent = cover(&person.person_id, "1");
            self.fake_images.answer_image(
                &content,
                pixels,
                BridgePictureFit::Cover,
                Ok(Some(png())),
            );
        }
    }

    pub fn row_height() -> f32 {
        GpuiLibraryRow::height().into()
    }
}
