//! A window with the Library over a fake library, whose album, artist and composer lists sort as
//! core's do.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_host::{
    browse::{album, Browse},
    people_window::{artists, composers},
    stage::theme,
    storage_action_stage,
    track_actions::TrackActionsFixture,
};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports, theme::GpuiWindowTheme, BridgeAlbumAppearance, BridgeAlbumsList,
    BridgeAlbumsListRows, BridgeArtistSortCriterion, BridgeArtistSortField, BridgeArtistSummary,
    BridgeComposerSortCriterion, BridgeComposerSortField, BridgeComposerSummary,
    BridgeCreditedName, BridgeError, BridgeErrorCategory, BridgeLackedAlbum, BridgeReleaseDetails,
    BridgeSortCriterion, BridgeSortDirection, BridgeSortField, LibraryHome, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageStore, LibrarySessionHandle};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::SidePaneMotion;
use bae_gpui_fake_core::{
    fake_config, FakeAnswers, FakeAppHandle, FakeImages, FakeLibrary, FakePeople,
    FakePeopleFixtures, FakePictureText, FakeStorage,
};
use bae_gpui_library_kit::QueueActions;
use bae_gpui_library_screen::{LibraryView, LibraryViewHost, LibraryViewParts, LibraryViewStores};
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_services::{
    app_error_alert::AppAlert, drag_payload::DragSession, ui_store::LibraryBrowserMode,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, size, App, AppContext, Bounds, Context, Entity, FocusHandle, IntoElement,
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Pixels, Point, Render,
    Styled, Task, TestAppContext, Window,
};

use crate::{
    album_page::stage::{owe_album_page, page, page_parts, tracks, Wiring},
    grid_fixture::{artist_sections, HostedLibrary},
    grid_window::GridWindowParts,
};

/// The window's size, at a scale of one.
const WIDTH: f32 = 1200.;
const HEIGHT: f32 = 900.;

/// The Credits of each track that has some.
pub(super) type Credits = FakeAnswers<String, Option<bae_gpui_bae_kit::BridgeTrackCredits>>;

/// What the fake library holds.
pub(super) struct Fixture {
    /// Its albums, numbered from one, the last added the highest number.
    pub(super) albums: usize,
    pub(super) artists: Vec<BridgeArtistSummary>,
    pub(super) composers: Vec<BridgeComposerSummary>,
    pub(super) people: FakePeopleFixtures,
    pub(super) credits: Credits,
    /// What Details shows of each release.
    pub(super) release_details: FakeAnswers<String, Option<BridgeReleaseDetails>>,
    /// The page of each album the library lacks.
    pub(super) lacked_albums: FakeAnswers<String, Option<BridgeLackedAlbum>>,
    /// Every read of a list fails, until the test calls [`LibraryStage::fail_lists`].
    pub(super) lists_fail: bool,
    /// The delete of an album fails.
    pub(super) delete_fails: bool,
    /// Whether the album of a deleted release goes with it.
    pub(super) release_takes_album: bool,
}

impl Default for Fixture {
    fn default() -> Self {
        Self {
            albums: 40,
            artists: artists(80),
            composers: composers(80),
            people: FakePeopleFixtures::default(),
            credits: Credits::default(),
            release_details: FakeAnswers::default(),
            lacked_albums: FakeAnswers::default(),
            lists_fail: false,
            delete_fails: false,
            release_takes_album: false,
        }
    }
}

/// Album `number`, by *Singer* when `number` is at most four and else by an artist of its own.
pub(super) fn numbered_album(number: usize) -> BridgeAlbumAppearance {
    let mut row = album(&format!("album-{number}"));
    row.album.title = format!("Album {number:02}");
    let artist = if number <= 4 { "Singer".into() } else { format!("Artist {number:02}") };
    row.album.artist_line.names = vec![BridgeCreditedName { name: artist, join: None, link: None }];
    row
}

/// The album grid, not grouped, with its albums sorted by `sort`.
pub(super) fn albums_sorted<const N: usize>(
    sort: [(BridgeSortField, BridgeSortDirection); N],
) -> BridgeAlbumsList {
    let sort = sort.map(|(field, direction)| BridgeSortCriterion { field, direction }).into();
    BridgeAlbumsList::AlbumGrid { sort, group_by_artist: false }
}

/// The artists list sorted by `field` in `direction`.
pub(super) fn artists_sorted(
    field: BridgeArtistSortField,
    direction: BridgeSortDirection,
) -> BridgeAlbumsList {
    BridgeAlbumsList::Artists { sort: vec![BridgeArtistSortCriterion { field, direction }] }
}

/// The artists list as the window first reads it.
pub(super) fn artists_by_name() -> BridgeAlbumsList {
    artists_sorted(BridgeArtistSortField::Name, BridgeSortDirection::Ascending)
}

/// The composers list as the window first reads it.
pub(super) fn composers_by_name() -> BridgeAlbumsList {
    let field = BridgeComposerSortField::Name;
    let direction = BridgeSortDirection::Ascending;
    BridgeAlbumsList::Composers { sort: vec![BridgeComposerSortCriterion { field, direction }] }
}

/// A failure that reading again can get past.
fn unreadable() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "database is locked")
}

/// The rows each list answers, sorted as its sort says.
fn rows(
    albums: Vec<usize>,
    artists: Vec<BridgeArtistSummary>,
    composers: Vec<BridgeComposerSummary>,
) -> impl Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync + 'static {
    move |list| match list {
        BridgeAlbumsList::AlbumGrid { sort, .. } => {
            let mut rows: Vec<(usize, BridgeAlbumAppearance)> =
                albums.iter().map(|&number| (number, numbered_album(number))).collect();
            rows.sort_by(|(a, a_row), (b, b_row)| {
                sort.iter()
                    .map(|criterion| {
                        let ascending = match criterion.field {
                            BridgeSortField::Title => a_row.album.title.cmp(&b_row.album.title),
                            BridgeSortField::Artist => a_row.album.artist_line.names[0]
                                .name
                                .cmp(&b_row.album.artist_line.names[0].name),
                            BridgeSortField::Year | BridgeSortField::DateAdded => a.cmp(b),
                        };
                        directed(ascending, &criterion.direction)
                    })
                    .find(|order| order.is_ne())
                    .unwrap_or_else(|| a.cmp(b))
            });
            BridgeAlbumsListRows::Albums { rows: rows.into_iter().map(|(_, row)| row).collect() }
        }
        BridgeAlbumsList::Artists { sort } => {
            let mut rows = artists.clone();
            rows.sort_by(|a, b| {
                sort.iter()
                    .map(|criterion| {
                        let ascending = match criterion.field {
                            BridgeArtistSortField::Name => a.name.cmp(&b.name),
                            BridgeArtistSortField::AlbumCount => {
                                a.count_line.count.cmp(&b.count_line.count)
                            }
                        };
                        directed(ascending, &criterion.direction)
                    })
                    .find(|order| order.is_ne())
                    .unwrap_or_else(|| a.name.cmp(&b.name))
            });
            BridgeAlbumsListRows::Artists { rows }
        }
        BridgeAlbumsList::Composers { sort } => {
            let mut rows = composers.clone();
            rows.sort_by(|a, b| {
                sort.iter()
                    .map(|criterion| {
                        let ascending = match criterion.field {
                            BridgeComposerSortField::Name => a.name.cmp(&b.name),
                            BridgeComposerSortField::WorkCount
                            | BridgeComposerSortField::LinkedReleaseCount => {
                                a.count_line.count.cmp(&b.count_line.count)
                            }
                        };
                        directed(ascending, &criterion.direction)
                    })
                    .find(|order| order.is_ne())
                    .unwrap_or_else(|| a.name.cmp(&b.name))
            });
            BridgeAlbumsListRows::Composers { rows }
        }
    }
}

fn directed(order: std::cmp::Ordering, direction: &BridgeSortDirection) -> std::cmp::Ordering {
    match direction {
        BridgeSortDirection::Ascending => order,
        BridgeSortDirection::Descending => order.reverse(),
    }
}

struct Root {
    view: Entity<LibraryView<FakeAppHandle, FakeImages>>,
    stack: Entity<Presentations>,
    focus: FocusHandle,
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.view.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.focus), cx)
    }
}

pub(super) struct LibraryStage {
    pub(super) window: HarnessWindow,
    pub(super) browse: Browse,
    pub(super) work: ViewWorkCounter,
    cx: TestAppContext,
    images: ImageStore<FakeImages>,
    preferences: tempfile::TempDir,
    artists: Vec<BridgeArtistSummary>,
    composers: Vec<BridgeComposerSummary>,
    /// The people the pages read, whose answers a test changes.
    pub(super) people: Arc<FakePeople>,
}

/// What the window's opening makes before the window.
struct Made {
    wiring: Wiring,
}

impl LibraryStage {
    /// The Library over `fixture`, showing the albums.
    #[expect(
        clippy::disallowed_methods,
        reason = "the test keeps the output folder in its own temporary folder"
    )]
    pub(super) async fn open(fixture: Fixture, cx: &mut TestAppContext) -> Self {
        let Fixture {
            albums,
            artists,
            composers,
            people,
            credits,
            release_details,
            lacked_albums,
            lists_fail,
            delete_fails,
            release_takes_album,
        } = fixture;
        let ids: Vec<usize> = (1..=albums).collect();
        let names: Vec<String> = ids.iter().map(|id| format!("album-{id}")).collect();
        let fixtures = Arc::new(people);
        let preset = Rc::new(RefCell::new(None));
        let saved = preset.clone();
        let library_people = fixtures.clone();
        let (listed_artists, listed_composers) = (artists.clone(), composers.clone());
        let browse = Browse::configured(
            &[],
            move |fake: &mut FakeLibrary| {
                fake.browse.listing.change(rows(ids, listed_artists, listed_composers), Vec::new());
                // The selection's read keeps a picked album only if the library has it.
                fake.browse
                    .selectable
                    .change(&names.iter().map(String::as_str).collect::<Vec<_>>());
                if lists_fail {
                    fake.browse.listing.fail_lists(Some(unreadable()));
                }
                // Back reads the title of the work or person it returns to.
                fake.people = library_people;
                fake.albums.credits = Arc::new(credits);
                fake.albums.details = Arc::new(release_details);
                fake.albums.lacked_albums = Arc::new(lacked_albums);
                storage_action_stage::seed_formats(fake);
                let saving = &fake.seed.as_ref().expect("the library opens").saving;
                saved.borrow_mut().replace(saving.last_save_preset.clone());
                fake.browse.release_order = vec!["release-of-album-38".into()];
                // Core's answer to a shift-click from album 40's card to album 38's.
                fake.browse.range = vec!["album-38".into(), "album-39".into(), "album-40".into()];
                let album_38 = tracks(38, 1, 4).track_groups.into_iter();
                let album_38 = album_38.flat_map(|group| group.tracks).map(|track| track.id);
                fake.tracks_of_choices = Some(Ok(album_38.collect()));
                fake.play = Some(Ok(bae_gpui_bae_kit::BridgePlayOutcome::Playing));
                fake.queue_add = Some(Ok(std::num::NonZeroU32::new(4)));
                fake.album_writes.write = Some(match delete_fails {
                    true => Err(BridgeError::internal("the delete cannot be written")),
                    false => Ok(()),
                });
                fake.album_writes.release_takes_album = release_takes_album;
            },
            cx,
        );
        let preferences = tempfile::tempdir().unwrap();
        let made = Made {
            wiring: Wiring {
                asked: Rc::default(),
                panels: Rc::default(),
                saves: Rc::default(),
                preset,
                preferences: preferences.path().to_owned(),
            },
        };
        let work = cx.update(|cx| {
            focus::bind_keys(cx);
            cx.set_reduce_motion(true);
            ViewWorkCounter::install(cx)
        });
        let people = Arc::new(FakePeople::new(browse.line.clone(), fixtures));
        let fake_images = FakeImages::new(browse.line.clone());
        let images = ImageStore::new(Arc::new(fake_images.clone()), cx.executor());
        let parts = Parts {
            line: browse.line.clone(),
            handle: browse.handle.clone(),
            host: browse.host.clone(),
            ui: browse.ui.clone(),
            alert: browse.alert.clone(),
            session: browse.session().clone(),
            library: browse.library.clone(),
            unanswered: browse.count.clone(),
            images: images.clone(),
            pictures: fake_images,
            people: people.clone(),
        };
        let opening = cx.update(|cx| {
            cx.open_window(Default::default(), move |window, cx| {
                let root = parts.root(made, window, cx);
                cx.new(|_| root)
            })
        });
        cx.run_until_parked();
        let handle = opening.await.unwrap();
        let mut window = HarnessWindow::new(handle.into(), cx);
        window.resize(size(px(WIDTH), px(HEIGHT)));
        window.scale(1.);
        let alert = browse.alert.clone();
        window.visual.update(|window, cx| {
            window.activate_window();
            let window = window.window_handle().window_id();
            alert.update(cx, |alert, cx| alert.place_pending(window, cx));
        });
        let mut stage = Self {
            window,
            browse,
            work,
            cx: cx.clone(),
            images,
            preferences,
            artists,
            composers,
            people,
        };
        let session = stage.browse.session().clone();
        stage.window.visual.update(|_, cx| {
            session.update(cx, |session, cx| session.start(cx));
        });
        stage.settle();
        stage
    }

    /// Answer each read the window asked, and draw what follows.
    pub(super) fn settle(&mut self) {
        let (count, images) = (self.browse.count.clone(), self.images.clone());
        self.browse
            .settling
            .wait(&self.cx, |_| count.value() + images.unanswered_images())
            .expect("the Library settles");
        self.window.visual.run_until_parked();
    }

    /// Change the UI store or the session as the app does elsewhere, then settle.
    pub(super) fn update(&mut self, change: impl FnOnce(&mut App)) {
        self.window.visual.update(|_, cx| change(cx));
        self.settle();
    }

    pub(super) fn show_mode(&mut self, mode: LibraryBrowserMode) {
        let ui = self.browse.ui.clone();
        self.update(|cx| ui.update(cx, |ui, cx| ui.set_library_browser_mode(mode, cx)));
    }

    pub(super) fn click(&mut self, id: &'static str) {
        self.window.click(id);
        self.settle();
    }

    /// [`Self::click`] with `modifiers` held.
    pub(super) fn click_holding(&mut self, id: &'static str, modifiers: Modifiers) {
        let at = self.middle(id);
        self.window.visual.simulate_click(at, modifiers);
        self.settle();
    }

    /// [`Self::click`] on what opens an album, whose page's reads wait for
    /// [`Self::answer_album_page`].
    pub(super) fn click_opening(&mut self, id: &'static str) {
        self.window.click(id);
    }

    /// [`Self::click_named`], as [`Self::click_opening`] is to [`Self::click`].
    pub(super) fn click_named_opening(&mut self, name: &str) {
        let at = self.named(name);
        self.window.visual.simulate_click(at, Modifiers::none());
    }

    pub(super) fn right_click(&mut self, id: &'static str) {
        self.right_click_waiting(id);
        self.settle();
    }

    /// [`Self::right_click`] while the reads that the window asked still wait for their answers.
    pub(super) fn right_click_waiting(&mut self, id: &'static str) {
        let at = self.middle(id);
        self.window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        self.window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    }

    /// Double click what opens an album, as [`Self::click_opening`] clicks it.
    pub(super) fn double_click_opening(&mut self, id: &'static str) {
        let position = self.middle(id);
        for click_count in 1..=2 {
            self.window.visual.simulate_event(MouseDownEvent {
                button: MouseButton::Left,
                position,
                click_count,
                ..Default::default()
            });
            self.window.visual.simulate_event(MouseUpEvent {
                button: MouseButton::Left,
                position,
                click_count,
                ..Default::default()
            });
        }
    }

    pub(super) fn bounds(&mut self, id: &'static str) -> Bounds<Pixels> {
        self.window
            .visual
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("The window has no control {id}: {:?}", self.words()))
    }

    pub(super) fn middle(&mut self, id: &'static str) -> Point<Pixels> {
        self.bounds(id).center()
    }

    pub(super) fn shows(&mut self, id: &'static str) -> bool {
        self.window.visual.debug_bounds(id).is_some()
    }

    /// Run `input` and hold the work it took to `budget`.
    pub(super) fn within(&mut self, budget: WorkBudget, input: impl FnOnce(&mut Self)) {
        self.work.take();
        input(self);
        budget.check(&self.work.take()).unwrap_or_else(|error| panic!("{error}"));
    }

    pub(super) fn words(&mut self) -> Vec<String> {
        self.window.painted_words()
    }

    pub(super) fn paints(&mut self, words: &str) -> bool {
        self.words().iter().any(|painted| painted == words)
    }

    /// The first painted words that start with `prefix`, in paint order.
    pub(super) fn painted(&mut self, prefix: &str) -> Vec<String> {
        self.words().into_iter().filter(|words| words.starts_with(prefix)).collect()
    }

    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        self.browse.line.arguments(name)
    }

    /// The lists whose count, and the lists whose view, the window has asked to read, each in
    /// the order it asked.
    pub(super) fn list_reads(&self) -> [Vec<String>; 2] {
        // A view's read names its first and last rows after its list.
        let views = self.calls("subscribe_list_view").into_iter().map(|read| {
            read.rsplitn(3, ", ").nth(2).expect("a view's read names its rows").to_owned()
        });
        [self.calls("subscribe_list_count"), views.collect()]
    }

    /// Expect the window's last read of a list's count, and of a list's view, to be of `list`.
    pub(super) fn expect_browse(&self, list: &BridgeAlbumsList) {
        let list = format!("{list:?}");
        let last = self.list_reads().map(|mut reads| reads.pop());
        assert_eq!(last, [Some(list.clone()), Some(list)]);
    }

    /// Change the albums the library holds to those numbered `numbers`.
    pub(super) fn change_albums(&mut self, numbers: Vec<usize>) {
        let rows = rows(numbers, self.artists.clone(), self.composers.clone());
        self.browse.listing.change(rows, Vec::new());
        self.settle();
    }

    /// While the grid is grouped, list its albums under `groups`, each an artist and how many
    /// albums they have, in the order the albums are sorted.
    pub(super) fn group_albums(&mut self, numbers: Vec<usize>, groups: &[(&str, u64)]) {
        self.list_groups(numbers, groups);
        self.settle();
    }

    /// [`Self::group_albums`], handing the window `first`'s new answer before the others.
    pub(super) fn group_albums_answering_first(
        &mut self,
        numbers: Vec<usize>,
        groups: &[(&str, u64)],
        first: &str,
    ) {
        self.list_groups(numbers, groups);
        self.window.visual.run_until_parked();
        assert!(self.browse.line.hand_on(first), "{first} has a new answer");
        self.window.visual.run_until_parked();
        self.settle();
    }

    fn list_groups(&mut self, numbers: Vec<usize>, groups: &[(&str, u64)]) {
        let sections = artist_sections(groups.iter().copied());
        let rows = rows(numbers, self.artists.clone(), self.composers.clone());
        self.browse.listing.change(rows, sections);
    }

    /// Make each read of a list fail, or answer again.
    pub(super) fn fail_lists(&mut self, fails: bool) {
        self.browse.listing.fail_lists(fails.then(unreadable));
        self.settle();
    }

    /// The last painted element named `name`, which is the one on top.
    pub(super) fn named(&mut self, name: &str) -> Point<Pixels> {
        let painted = self.window.painted_elements();
        painted
            .iter()
            .rev()
            .find(|(_, label, _)| label == name)
            .unwrap_or_else(|| panic!("nothing is named {name}: {painted:?}"))
            .2
            .center()
    }

    pub(super) fn click_named(&mut self, name: &str) {
        let at = self.named(name);
        self.window.visual.simulate_click(at, Modifiers::none());
        self.settle();
    }

    /// Turn the wheel over the view under the heading by `lines`, negative to scroll down.
    pub(super) fn wheel(&mut self, lines: f32) {
        self.window.wheel(point(px(150.), px(500.)), point(0., lines));
        self.settle();
    }

    /// How far down the window the view's name is, which a collapsed heading raises.
    pub(super) fn heading(&mut self) -> Pixels {
        self.middle("library-view").y
    }

    /// Have the fake answer the reads of the open album `number`'s page, then settle.
    pub(super) fn answer_album_page(&mut self, number: usize) {
        let ui = self.browse.ui.clone();
        self.window.visual.run_until_parked();
        let request = self
            .window
            .visual
            .update(|_, cx| ui.read(cx).album_request())
            .expect("an album is open");
        let release = request
            .chosen_release_id
            .clone()
            .unwrap_or_else(|| format!("release-of-album-{number}"));
        let mut detail = page(number, &[&release], &release);
        // A page opened at a track has it, as its first.
        if let Some(track_id) = &request.track_id {
            detail.track_list.track_groups[0].tracks[0].id.clone_from(track_id);
        }
        owe_album_page(&self.browse.handle, &request, &detail);
        self.settle();
    }

    /// The album that the window has open.
    pub(super) fn open_album(&mut self) -> Option<String> {
        let ui = self.browse.ui.clone();
        self.window.visual.update(|_, cx| ui.read(cx).album_request()).map(|open| open.album_id)
    }

    /// What album `number`, the open one, leaving the library changes in the fake: each read of
    /// its page answers that there is no such album, and the grid's list does not have it.
    /// Nothing is handed on.
    pub(super) fn album_leaves(&mut self, number: usize) -> impl FnOnce() + Send + 'static {
        let ui = self.browse.ui.clone();
        let request = self
            .window
            .visual
            .update(|_, cx| ui.read(cx).album_request())
            .expect("an album is open");
        let reads = self.browse.handle.album_page_reads();
        let listing = self.browse.listing.clone();
        let others = (1..=40).filter(|&other| other != number).collect();
        let rows = rows(others, self.artists.clone(), self.composers.clone());
        move || {
            reads.answer_head(request.album_id.clone(), None);
            reads.answer_release(request.clone(), None);
            reads.answer_choices_and_tracks(&request, None);
            listing.change(rows, Vec::new());
        }
    }

    /// The title of the error that the app's alert shows in this window.
    pub(super) fn alert_title(&mut self) -> Option<String> {
        let alert = self.browse.alert.clone();
        self.window.visual.update(|window, cx| {
            match &alert.read(cx).shown(window.window_handle().window_id())?.alert {
                AppAlert::Error { title, .. } => title.clone(),
                AppAlert::CutOff { .. } => None,
            }
        })
    }

    /// Have the fake owe the head of album `number`, which Back reads to name it.
    pub(super) fn owe_back_title(&self, number: usize) {
        let release = format!("release-of-album-{number}");
        let head = page(number, &[&release], &release).head;
        let reads = self.browse.handle.album_page_reads();
        reads.answer_head(head.album.id.clone(), Some(head));
    }

    /// Close the window.
    pub(super) fn close(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.cx.run_until_parked();
        drop(self.preferences);
    }
}

/// What the window's views are built from.
struct Parts {
    line: bae_gpui_fake_core::OwedAnswers,
    handle: Arc<FakeAppHandle>,
    host: Arc<bae_gpui_fake_core::FakeBridgeHost>,
    ui: Entity<bae_gpui_services::ui_store::UiStore>,
    alert: Entity<bae_gpui_services::app_error_alert::AppErrorAlert>,
    session: Entity<bae_gpui_library_kit::LibraryBrowseSession>,
    library: Rc<bae_gpui_bae_kit_services::Library<FakeAppHandle>>,
    unanswered: bae_gpui_bae_kit_store::UnansweredCount,
    images: ImageStore<FakeImages>,
    pictures: FakeImages,
    people: Arc<FakePeople>,
}

impl Parts {
    fn root(self, made: Made, window: &mut Window, cx: &mut App) -> Root {
        let Self {
            line,
            handle,
            host,
            ui,
            alert,
            session,
            library,
            unanswered,
            images,
            pictures,
            people,
        } = self;
        let window_theme = GpuiWindowTheme::fixed(theme(), cx);
        let root = cx.focus_handle();
        let preset = made.wiring.preset.borrow().clone().expect("the library has a save format");
        let strings = bae_gpui_test_support::test_strings::english().into_entity(cx);
        let stack = cx.new(|cx| {
            Presentations::new(
                root.clone(),
                window_theme.clone(),
                strings.clone(),
                true,
                window,
                cx,
            )
        });
        let track_actions = TrackActionsFixture::over(
            ui.clone(),
            alert.clone(),
            unanswered.clone(),
            handle.clone(),
            preset,
            Rc::new(|_, _, _, _, _| None),
            stack.clone(),
            window_theme.clone(),
            cx,
        );
        let hosted = HostedLibrary {
            core: host,
            handle: handle.clone(),
            images: images.clone(),
            pictures,
            unanswered: unanswered.clone(),
        };
        let parts = GridWindowParts {
            ui: ui.clone(),
            alert,
            stack: stack.clone(),
            theme: window_theme.clone(),
            strings: strings.clone(),
        };
        let storage = FakeStorage::new(line.clone());
        let album_page = Rc::new(page_parts(&hosted, &parts, &storage, &made.wiring, cx));
        let drag = Rc::new(DragSession::default());
        let queue = Rc::new(QueueActions::new(
            library.clone(),
            ui.clone(),
            strings.clone(),
            track_actions.playback_store.clone(),
            drag.clone(),
            unanswered.clone(),
        ));
        let picture_services = PictureServices::new(
            people,
            images,
            ui,
            strings,
            window_theme,
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            Rc::new(|error| panic!("a read did not cancel: {error}")),
            unanswered.clone(),
        );
        let config = cx.new(|_| fake_config("library"));
        let view = cx.new(|cx| {
            LibraryView::new(
                LibraryViewStores::new(
                    session,
                    cx.new(|_| LibraryHome::Cloud),
                    config,
                    stack.clone(),
                    drag,
                    unanswered,
                    Rc::new(SidePaneMotion::new(false)),
                ),
                LibraryViewParts::new(
                    library,
                    queue,
                    album_page,
                    track_actions.projections.clone(),
                    track_actions.actions.clone(),
                    picture_services,
                ),
                LibraryViewHost::new(
                    |_, _| {},
                    Rc::new(|_, _, _| Task::ready(Ok(()))),
                    Rc::new(|_, _, _| Ok(())),
                    Arc::new(FakePictureText::default()),
                    |operation, error, _| panic!("{operation}: {error}"),
                    |operation, error| panic!("{operation}: {error}"),
                ),
                window,
                cx,
            )
        });
        window.focus(&root, cx);
        Root { view, stack, focus: root }
    }
}
