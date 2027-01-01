//! The Library: the heading over the albums, the artists or the composers, or over the person's
//! or work's page opened in their place.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_album_page::{AlbumPageParts, GpuiLackedAlbum, LackedAlbumParts};
use bae_gpui_bae_kit::{
    BridgeArtistSummary, BridgeComposerSummary, BridgeConfig, BridgeError, LibraryHome,
};
use bae_gpui_bae_kit_services::{
    Downloads, ImageCore, Library, LibraryCalls, LibraryProjectionStore, LibrarySessionHandle,
    ReleaseEditor, Sync, WorkPageReads,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::SidePaneMotion;
use bae_gpui_library_browse::{
    BrowseSummaryDisplay, GpuiLackedWork, GpuiLibraryPeople, GpuiLibraryPersonMerge,
    GpuiPersonPage, GpuiWorkPage, LibraryPagePlace, LibraryPageServices, LibraryPeopleHost,
    LibraryPeopleLook, LibraryPeopleStores, PersonPageActions, PersonPageCore,
};
use bae_gpui_library_kit::{LibraryBrowseSession, ListedTrackActions, QueueActions};
use bae_gpui_page_heading::{GpuiLibraryBack, LibraryPageScrolls};
use bae_gpui_picture_gallery::{PictureDialog, PictureServices};
use bae_gpui_services::{
    artwork::PictureTextReader,
    drag_payload::DragSession,
    header_collapse::HeaderCollapse,
    outputs::OutputCalls,
    track_save::TrackSave,
    ui_store::{web_page_opener, LibraryBrowserMode, LibraryPage, UiStore},
    web_links::OpenPage,
};
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    StyleRefinement, Styled, Window,
};

use crate::{
    lacked_album_page::LackedAlbumPage,
    library_albums::{GpuiLibraryAlbums, LibraryAlbumsStores},
    library_heading_container::{GpuiLibraryHeadingContainer, HeadingOver, LibraryHeadingStores},
};

/// The stores of the open library that the view shows and changes.
pub struct LibraryViewStores {
    session: Entity<LibraryBrowseSession>,
    home: Entity<LibraryHome>,
    config: Entity<BridgeConfig>,
    stack: Entity<Presentations>,
    drag: Rc<DragSession>,
    unanswered: UnansweredCount,
    side_pane: Rc<SidePaneMotion>,
}

impl LibraryViewStores {
    /// `home` is where the library is kept, which the question before a delete names, `stack`
    /// presents the window's menus, sheets and alerts, and `side_pane` is the clock of
    /// the window's side pane, which the albums move on.
    pub fn new(
        session: Entity<LibraryBrowseSession>,
        home: Entity<LibraryHome>,
        config: Entity<BridgeConfig>,
        stack: Entity<Presentations>,
        drag: Rc<DragSession>,
        unanswered: UnansweredCount,
        side_pane: Rc<SidePaneMotion>,
    ) -> Self {
        Self { session, home, config, stack, drag, unanswered, side_pane }
    }
}

type OpenKeySettings = Rc<dyn Fn(&mut Window, &mut App)>;
type Report = Rc<dyn Fn(&'static str, &BridgeError, &mut App)>;
type CancelFailed = Rc<dyn Fn(&'static str, &BridgeError)>;

/// What the view asks of the window around it.
pub struct LibraryViewHost {
    open_key_settings: OpenKeySettings,
    open_page: OpenPage,
    picture_dialog: PictureDialog,
    text_reader: Arc<dyn PictureTextReader>,
    report: Report,
    cancel_failed: CancelFailed,
}

impl LibraryViewHost {
    /// `open_key_settings` opens the settings where a person adds their Discogs key, `open_page`
    /// opens a web page in the browser, `picture_dialog` asks the desktop for a picture file and
    /// `text_reader` reads the text of a picture the lightbox shows.
    /// `report` logs a failure of the named operation and shows it to the person, and
    /// `cancel_failed` logs a failure to end a read.
    pub fn new(
        open_key_settings: impl Fn(&mut Window, &mut App) + 'static,
        open_page: OpenPage,
        picture_dialog: PictureDialog,
        text_reader: Arc<dyn PictureTextReader>,
        report: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
        cancel_failed: impl Fn(&'static str, &BridgeError) + 'static,
    ) -> Self {
        Self {
            open_key_settings: Rc::new(open_key_settings),
            open_page,
            picture_dialog,
            text_reader,
            report: Rc::new(report),
            cancel_failed: Rc::new(cancel_failed),
        }
    }
}

/// What the view's pages read, write and draw with.
pub struct LibraryViewParts<H, C, E, R, S, D, I, P>
where
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    library: Rc<Library<H>>,
    queue: Rc<QueueActions<H>>,
    album_page: Rc<AlbumPageParts<H, C, E, R, S, D, I>>,
    projections: Entity<LibraryProjectionStore>,
    track_actions: ListedTrackActions<H, C, E>,
    pictures: PictureServices<P, I>,
}

impl<H, C, E, R, S, D, I, P> LibraryViewParts<H, C, E, R, S, D, I, P>
where
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    /// The grid's commands write through `queue`, and `album_page` is what the page of an album
    /// that opens in the grid reads and draws with. A work's page reads with `projections` and
    /// has the track rows' `track_actions`. `pictures` has the people's reads and writes, with
    /// the window's stores, strings and theme.
    pub fn new(
        library: Rc<Library<H>>,
        queue: Rc<QueueActions<H>>,
        album_page: Rc<AlbumPageParts<H, C, E, R, S, D, I>>,
        projections: Entity<LibraryProjectionStore>,
        track_actions: ListedTrackActions<H, C, E>,
        pictures: PictureServices<P, I>,
    ) -> Self {
        Self { library, queue, album_page, projections, track_actions, pictures }
    }
}

/// Shows the person or the work with this id in the page already open.
type ShowInPage = Box<dyn Fn(String, &mut App)>;

/// A page that fills the Library, which shows another of its kind in itself.
struct OpenedPage {
    view: AnyView,
    show: ShowInPage,
}

type BuildPeople = Box<dyn Fn(&mut Window, &mut App) -> AnyView>;
type BuildPage = Box<dyn Fn(String, &mut Window, &mut App) -> OpenedPage>;

/// Builds each view that stands in the albums' place.
struct Builders {
    artists: BuildPeople,
    composers: BuildPeople,
    person: BuildPage,
    work: BuildPage,
    lacked_album: BuildPage,
    lacked_work: BuildPage,
}

/// What the Library shows under its heading.
enum Shown {
    Albums,
    People(LibraryBrowserMode, AnyView),
    Page(LibraryPage, OpenedPage),
}

/// The Library: its heading, with Back, over the albums, the artists or the composers, or the
/// page that the UI store opened in their place.
pub struct LibraryView<H: LibrarySessionHandle, I: ImageCore> {
    ui: Entity<UiStore>,
    albums: Entity<GpuiLibraryAlbums<H, I>>,
    /// A view of its own, so that a change that only the heading shows renders nothing under it.
    heading: Entity<GpuiLibraryHeadingContainer>,
    builders: Builders,
    shown: Shown,
}

impl<H: LibrarySessionHandle + LibraryCalls, I: ImageCore> LibraryView<H, I> {
    pub fn new<C, E, R, S, D, P>(
        stores: LibraryViewStores,
        parts: LibraryViewParts<H, C, E, R, S, D, I, P>,
        host: LibraryViewHost,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        C: OutputCalls,
        E: TrackSave,
        R: ReleaseEditor,
        S: Sync,
        D: Downloads,
        P: PersonPageCore + WorkPageReads,
    {
        let LibraryViewStores { session, home, config, stack, drag, unanswered, side_pane } =
            stores;
        let LibraryViewParts { library, queue, album_page, projections, track_actions, pictures } =
            parts;
        let LibraryViewHost {
            open_key_settings,
            open_page,
            picture_dialog,
            text_reader,
            report,
            cancel_failed,
        } = host;
        let (ui, strings, theme) =
            (pictures.ui().clone(), pictures.strings().clone(), pictures.theme().clone());

        let page_collapse = Rc::<RefCell<HeaderCollapse>>::default();
        let scrolls = {
            let collapse = page_collapse.clone();
            cx.new(|_| LibraryPageScrolls::new(collapse))
        };
        let on_cancel_error = {
            let cancel_failed = cancel_failed.clone();
            move |error: BridgeError| cancel_failed("Cancel an album place read", &error)
        };
        let back = {
            let (session, ui, strings, theme) =
                (session.clone(), ui.clone(), strings.clone(), theme.clone());
            let (library, unanswered) = (library.clone(), unanswered.clone());
            cx.new(|cx| {
                GpuiLibraryBack::new(
                    &library,
                    session,
                    ui,
                    strings,
                    theme,
                    unanswered,
                    move |operation, error, cx| report(operation, error, cx),
                    move |operation, error| cancel_failed(operation, error),
                    cx,
                )
            })
        };
        let lacked_album = {
            let (page_strings, page_theme) = (strings.clone(), theme.clone());
            let reads = library.album_page_reads();
            let images = pictures.images().clone();
            let actions = track_actions.clone();
            let open_web_page = web_page_opener(open_page.clone(), ui.clone(), strings.clone());
            let parts = LackedAlbumParts::new(open_web_page, ui.clone(), unanswered.clone());
            let scrolls = scrolls.clone();
            Box::new(move |item: String, window: &mut Window, cx: &mut App| {
                let (reads, images) = (reads.clone(), images.clone());
                let (credits, parts) = (actions.credits_parts(), parts.clone());
                let album = cx.new(|cx| {
                    GpuiLackedAlbum::new(item, reads, images, credits, parts, window, cx)
                });
                let (strings, theme) = (page_strings.clone(), page_theme.clone());
                let page = cx.new(|cx| LackedAlbumPage::new(album, strings, theme, &scrolls, cx));
                OpenedPage {
                    view: page.clone().into(),
                    show: Box::new(move |item, cx| {
                        page.update(cx, |page, cx| page.show(item, cx));
                    }),
                }
            })
        };
        let albums_collapse = Rc::<RefCell<HeaderCollapse>>::default();
        let heading = {
            let stores = LibraryHeadingStores::new(
                session.clone(),
                config.clone(),
                stack.clone(),
                scrolls.clone(),
                page_collapse,
                albums_collapse,
                side_pane.clone(),
            );
            cx.new(|cx| GpuiLibraryHeadingContainer::new(stores, &pictures, back, cx))
        };
        let albums = {
            let stores = LibraryAlbumsStores::new(
                session.clone(),
                ui.clone(),
                home,
                config.clone(),
                stack.clone(),
                drag,
                unanswered,
                side_pane,
            );
            let open_key_settings = open_key_settings.clone();
            let heading = heading.clone();
            cx.new(|cx| {
                GpuiLibraryAlbums::new(
                    stores,
                    heading,
                    &pictures,
                    library,
                    queue,
                    album_page,
                    move |window, cx| open_key_settings(window, cx),
                    on_cancel_error,
                    window,
                    cx,
                )
            })
        };
        let services = LibraryPageServices::new(
            pictures.clone(),
            session.clone(),
            scrolls.clone(),
            stack.clone(),
            open_page,
            picture_dialog,
            text_reader,
        );
        let people = PeopleBuilder {
            session: session.clone(),
            ui: ui.clone(),
            config: config.clone(),
            scrolls: scrolls.clone(),
            stack: stack.clone(),
            pictures: pictures.clone(),
            services: services.clone(),
            open_key_settings,
        };
        let person = {
            let (services, pictures, stack) = (services.clone(), pictures, stack.clone());
            Box::new(move |person_id: String, window: &mut Window, cx: &mut App| {
                let page = person_page(
                    person_id,
                    LibraryPagePlace::InPlace,
                    &services,
                    &pictures,
                    &stack,
                    window,
                    cx,
                );
                OpenedPage {
                    view: page.clone().into(),
                    show: Box::new(move |person_id, cx| {
                        page.update(cx, |page, cx| page.show(person_id, cx));
                    }),
                }
            })
        };
        let lacked_work = {
            let services = services.clone();
            Box::new(move |work_key: String, window: &mut Window, cx: &mut App| {
                let services = services.clone();
                let page = cx.new(|cx| GpuiLackedWork::new(work_key, services, window, cx));
                OpenedPage {
                    view: page.clone().into(),
                    show: Box::new(move |work_key, cx| {
                        page.update(cx, |page, cx| page.show(work_key, cx));
                    }),
                }
            })
        };
        let work = Box::new(move |work_id: String, window: &mut Window, cx: &mut App| {
            let (services, projections) = (services.clone(), projections.clone());
            let actions = track_actions.clone();
            let page =
                cx.new(|cx| GpuiWorkPage::new(work_id, services, projections, actions, window, cx));
            OpenedPage {
                view: page.clone().into(),
                show: Box::new(move |work_id, cx| {
                    page.update(cx, |page, cx| page.show(work_id, cx));
                }),
            }
        });
        let builders = Builders {
            artists: people.clone().build::<BridgeArtistSummary>(),
            composers: people.build::<BridgeComposerSummary>(),
            person,
            work,
            lacked_album,
            lacked_work,
        };

        cx.observe_in(&ui, window, |view, _, window, cx| view.follow(window, cx)).detach();
        let mut view = Self { ui, albums, heading, builders, shown: Shown::Albums };
        view.follow(window, cx);
        view
    }

    /// Show what the UI store says: the page opened in place, else the view of its mode.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ui = self.ui.read(cx);
        let mode = ui.library_browser_mode();
        let page = ui.library_pages().last().cloned();
        match (page, &mut self.shown) {
            (Some(page), Shown::Page(shown, _)) if *shown == page => return,
            (
                Some(LibraryPage::Person(id)),
                Shown::Page(shown @ LibraryPage::Person(_), opened),
            )
            | (Some(LibraryPage::Work(id)), Shown::Page(shown @ LibraryPage::Work(_), opened))
            | (
                Some(LibraryPage::LackedAlbum(id)),
                Shown::Page(shown @ LibraryPage::LackedAlbum(_), opened),
            )
            | (
                Some(LibraryPage::LackedWork(id)),
                Shown::Page(shown @ LibraryPage::LackedWork(_), opened),
            ) => {
                (opened.show)(id.clone(), cx);
                *shown = match shown {
                    LibraryPage::Person(_) => LibraryPage::Person(id),
                    LibraryPage::Work(_) => LibraryPage::Work(id),
                    LibraryPage::LackedAlbum(_) => LibraryPage::LackedAlbum(id),
                    LibraryPage::LackedWork(_) => LibraryPage::LackedWork(id),
                };
            }
            (Some(page), _) => {
                let opened = match &page {
                    LibraryPage::Person(id) => (self.builders.person)(id.clone(), window, cx),
                    LibraryPage::Work(id) => (self.builders.work)(id.clone(), window, cx),
                    LibraryPage::LackedAlbum(id) => {
                        (self.builders.lacked_album)(id.clone(), window, cx)
                    }
                    LibraryPage::LackedWork(id) => {
                        (self.builders.lacked_work)(id.clone(), window, cx)
                    }
                };
                self.shown = Shown::Page(page, opened);
            }
            (None, Shown::Albums) if mode == LibraryBrowserMode::Albums => return,
            (None, Shown::People(shown, _)) if *shown == mode => return,
            (None, _) => {
                self.shown = match mode {
                    LibraryBrowserMode::Albums => Shown::Albums,
                    LibraryBrowserMode::Artists => {
                        Shown::People(mode, (self.builders.artists)(window, cx))
                    }
                    LibraryBrowserMode::Composers => {
                        Shown::People(mode, (self.builders.composers)(window, cx))
                    }
                };
            }
        }
        let over = match &self.shown {
            Shown::Albums => HeadingOver::View(LibraryBrowserMode::Albums),
            Shown::People(mode, _) => HeadingOver::View(*mode),
            Shown::Page(..) => HeadingOver::Page,
        };
        self.heading.update(cx, |heading, cx| heading.stand_over(over, cx));
        cx.notify();
    }
}

/// The reads and stores that the artists and composers views are built from.
struct PeopleBuilder<P, I: ImageCore> {
    session: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    config: Entity<BridgeConfig>,
    scrolls: Entity<LibraryPageScrolls>,
    stack: Entity<Presentations>,
    pictures: PictureServices<P, I>,
    services: LibraryPageServices<P, I>,
    open_key_settings: OpenKeySettings,
}

impl<P, I: ImageCore> Clone for PeopleBuilder<P, I> {
    fn clone(&self) -> Self {
        Self {
            session: self.session.clone(),
            ui: self.ui.clone(),
            config: self.config.clone(),
            scrolls: self.scrolls.clone(),
            stack: self.stack.clone(),
            pictures: self.pictures.clone(),
            services: self.services.clone(),
            open_key_settings: self.open_key_settings.clone(),
        }
    }
}

impl<P: PersonPageCore, I: ImageCore> PeopleBuilder<P, I> {
    /// Builds the view of `Row`'s people, the person picked beside them on their page.
    fn build<Row: BrowseSummaryDisplay>(self) -> BuildPeople {
        Box::new(move |window, cx| {
            let builder = self.clone();
            let stores = LibraryPeopleStores::new(
                builder.session,
                builder.ui,
                builder.config,
                builder.scrolls,
                builder.stack.clone(),
            );
            let look = LibraryPeopleLook::new(
                builder.pictures.images().clone(),
                builder.pictures.strings().clone(),
                builder.pictures.theme().clone(),
            );
            let (services, pictures, stack) = (builder.services, builder.pictures, builder.stack);
            let open_key_settings = builder.open_key_settings;
            let host = LibraryPeopleHost::new(
                move |person_id, window, cx| {
                    let place = LibraryPagePlace::BesideList;
                    let id = person_id.to_owned();
                    person_page(id, place, &services, &pictures, &stack, window, cx).into()
                },
                move |window, cx| open_key_settings(window, cx),
            );
            cx.new(|cx| GpuiLibraryPeople::<Row>::new(stores, look, host, window, cx)).into()
        })
    }
}

/// The page of `person_id`, whose *Merge…* opens the merge sheet over the window.
fn person_page<P: PersonPageCore, I: ImageCore>(
    person_id: String,
    place: LibraryPagePlace,
    services: &LibraryPageServices<P, I>,
    pictures: &PictureServices<P, I>,
    stack: &Entity<Presentations>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiPersonPage<P, I>> {
    let (pictures, stack) = (pictures.clone(), stack.clone());
    let actions = PersonPageActions {
        merge: Box::new(move |person_id, head, window, cx| {
            let (pictures, stack) = (pictures.clone(), stack.clone());
            GpuiLibraryPersonMerge::open(person_id, head, pictures, stack, window, cx);
        }),
    };
    let services = services.clone();
    cx.new(|cx| GpuiPersonPage::new(person_id, place, services, actions, window, cx))
}

impl<H: LibrarySessionHandle + LibraryCalls, I: ImageCore> Render for LibraryView<H, I> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        // Cached, as the heading is, so that another draw of the window renders neither.
        let heading = || GpuiLibraryHeadingContainer::embedded(&self.heading, cx);
        let (heading, content) = match &self.shown {
            // The albums place the heading themselves.
            Shown::Albums => (None, AnyView::from(self.albums.clone())),
            Shown::People(_, view) => (Some(heading()), view.clone()),
            Shown::Page(_, page) => (Some(heading()), page.view.clone()),
        };
        div().size_full().flex().flex_col().children(heading).child(
            div().flex_1().min_h_0().child(content.cached(StyleRefinement::default().size_full())),
        )
    }
}
