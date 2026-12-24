//! The Library: the heading over the albums, the artists or the composers, or over the person's
//! or work's page opened in their place.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_album_grid::{GpuiHeadingBesidePane, GpuiLibraryHeading};
use bae_gpui_album_page::AlbumPageParts;
use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeArtistSummary, BridgeComposerSummary, BridgeConfig, BridgeError,
};
use bae_gpui_bae_kit_services::{
    Downloads, ImageCore, Library, LibraryCalls, LibraryProjectionStore, LibrarySessionHandle,
    ReleaseEditor, Sync, WorkPageReads,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::SidePaneMotion;
use bae_gpui_library_browse::{
    BrowseSummaryDisplay, GpuiLibraryPeople, GpuiLibraryPersonMerge, GpuiPersonPage, GpuiWorkPage,
    LibraryPagePlace, LibraryPageServices, LibraryPeopleHost, LibraryPeopleLook,
    LibraryPeopleStores, PersonPageActions, PersonPageCore,
};
use bae_gpui_library_kit::{LibraryBrowseSession, ListedTrackActions, QueueActions};
use bae_gpui_page_heading::{GpuiLibraryBack, LibraryPageScrolls};
use bae_gpui_picture_gallery::{PictureDialog, PictureServices};
use bae_gpui_services::{
    drag_payload::DragSession,
    header_collapse::HeaderCollapse,
    outputs::OutputCalls,
    track_save::TrackSave,
    ui_store::{LibraryBrowserMode, LibraryPage, UiStore},
    web_links::OpenPage,
};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement,
    ParentElement, Render, StyleRefinement, Styled, Window,
};

use crate::{
    heading_controls::{group_by_artist, sort_row, view_title, SortFailures},
    library_albums::{GpuiLibraryAlbums, LibraryAlbumsStores},
};

/// The stores of the open library that the view shows and changes.
pub struct LibraryViewStores {
    session: Entity<LibraryBrowseSession>,
    config: Entity<BridgeConfig>,
    stack: Entity<Presentations>,
    drag: Rc<DragSession>,
    unanswered: UnansweredCount,
    side_pane: Rc<SidePaneMotion>,
}

impl LibraryViewStores {
    /// `stack` presents the window's menus, sheets and alerts, and `side_pane` is the clock of
    /// the window's side pane, which the albums move on.
    pub fn new(
        session: Entity<LibraryBrowseSession>,
        config: Entity<BridgeConfig>,
        stack: Entity<Presentations>,
        drag: Rc<DragSession>,
        unanswered: UnansweredCount,
        side_pane: Rc<SidePaneMotion>,
    ) -> Self {
        Self { session, config, stack, drag, unanswered, side_pane }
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
    report: Report,
    cancel_failed: CancelFailed,
}

impl LibraryViewHost {
    /// `open_key_settings` opens the settings where a person adds their Discogs key, `open_page`
    /// opens a web page in the browser and `picture_dialog` asks the desktop for a picture file.
    /// `report` logs a failure of the named operation and shows it to the person, and
    /// `cancel_failed` logs a failure to end a read.
    pub fn new(
        open_key_settings: impl Fn(&mut Window, &mut App) + 'static,
        open_page: OpenPage,
        picture_dialog: PictureDialog,
        report: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
        cancel_failed: impl Fn(&'static str, &BridgeError) + 'static,
    ) -> Self {
        Self {
            open_key_settings: Rc::new(open_key_settings),
            open_page,
            picture_dialog,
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
    session: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    config: Entity<BridgeConfig>,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    albums: Entity<GpuiLibraryAlbums<H, I>>,
    back: Entity<GpuiLibraryBack>,
    /// How far the heading has collapsed over the artists, the composers or a page.
    page_collapse: Rc<RefCell<HeaderCollapse>>,
    builders: Builders,
    shown: Shown,
    title_focus: FocusHandle,
    group_focus: FocusHandle,
    /// The clock of the window's side pane, which the albums' heading moves on.
    side_pane: Rc<SidePaneMotion>,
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
        let LibraryViewStores { session, config, stack, drag, unanswered, side_pane } = stores;
        let LibraryViewParts { library, queue, album_page, projections, track_actions, pictures } =
            parts;
        let LibraryViewHost { open_key_settings, open_page, picture_dialog, report, cancel_failed } =
            host;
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
        let albums = {
            let stores = LibraryAlbumsStores::new(
                session.clone(),
                ui.clone(),
                config.clone(),
                stack.clone(),
                drag,
                unanswered,
                side_pane.clone(),
            );
            let open_key_settings = open_key_settings.clone();
            cx.new(|cx| {
                GpuiLibraryAlbums::new(
                    stores,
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
        };

        cx.observe_in(&ui, window, |view, _, window, cx| view.follow(window, cx)).detach();
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        {
            let session = session.read(cx);
            let (albums, composers, artists) = (
                session.albums().0.clone(),
                session.composers().0.clone(),
                session.artists().0.clone(),
            );
            cx.observe(&albums, |_, _, cx| cx.notify()).detach();
            cx.observe(&composers, |_, _, cx| cx.notify()).detach();
            cx.observe(&artists, |_, _, cx| cx.notify()).detach();
        }
        cx.observe(&scrolls, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&config, |_, _, cx| cx.notify()).detach();
        let mut view = Self {
            session,
            ui,
            config,
            stack,
            strings,
            theme,
            albums,
            back,
            page_collapse,
            builders,
            shown: Shown::Albums,
            title_focus: cx.focus_handle(),
            group_focus: cx.focus_handle(),
            side_pane,
        };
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
            | (Some(LibraryPage::Work(id)), Shown::Page(shown @ LibraryPage::Work(_), opened)) => {
                (opened.show)(id.clone(), cx);
                *shown = match shown {
                    LibraryPage::Person(_) => LibraryPage::Person(id),
                    LibraryPage::Work(_) => LibraryPage::Work(id),
                };
            }
            (Some(page), _) => {
                let opened = match &page {
                    LibraryPage::Person(id) => (self.builders.person)(id.clone(), window, cx),
                    LibraryPage::Work(id) => (self.builders.work)(id.clone(), window, cx),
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
        cx.notify();
    }

    /// The controls of the view `mode`, after its name.
    fn controls(
        &mut self,
        mode: LibraryBrowserMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let failures = SortFailures { ui: self.ui.clone(), strings: self.strings.clone() };
        let row = div().flex().items_center().gap(ThemeSpace::RELATED);
        let session = self.session.read(cx);
        match mode {
            LibraryBrowserMode::Albums => {
                let slot = session.albums().0.clone();
                row.child(group_by_artist(
                    &self.session,
                    &self.group_focus,
                    &self.strings,
                    theme,
                    cx,
                ))
                .child(sort_row(&slot, failures, &self.stack, theme, window, cx))
            }
            LibraryBrowserMode::Composers => {
                let slot = session.composers().0.clone();
                row.child(sort_row(&slot, failures, &self.stack, theme, window, cx))
            }
            LibraryBrowserMode::Artists => {
                let slot = session.artists().0.clone();
                row.child(sort_row(&slot, failures, &self.stack, theme, window, cx))
            }
        }
        .into_any_element()
    }

    fn heading(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let mode = self.ui.read(cx).library_browser_mode();
        let has_back = self.session.read(cx).back_step(mode, cx).is_some();
        let back = has_back.then(|| self.back.clone().into_any_element());
        if matches!(self.shown, Shown::Page(..)) {
            return GpuiLibraryHeading::Back(self.back.clone().into_any_element()).element(theme);
        }
        let title =
            view_title(mode, &self.title_focus, &self.ui, &self.stack, &self.strings, window, cx);
        let controls = Some(self.controls(mode, window, cx));
        let collapse = match self.shown {
            Shown::Albums => self.albums.read(cx).collapse(cx),
            Shown::People(..) | Shown::Page(..) => self.page_collapse.clone(),
        };
        let full_width = self.config.read(cx).library_full_width;
        let heading = GpuiLibraryHeading::Titled { back, title, controls, full_width, collapse }
            .element(theme);
        match self.shown {
            // The albums move to their new places as the side pane does, and the heading
            // stays in line with the first column.
            Shown::Albums => {
                GpuiHeadingBesidePane { side_pane: self.side_pane.clone(), full_width, heading }
                    .into_any_element()
            }
            Shown::People(..) | Shown::Page(..) => heading,
        }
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
        merge: Box::new(move |person, window, cx| {
            GpuiLibraryPersonMerge::open(person, pictures.clone(), stack.clone(), window, cx);
        }),
    };
    let services = services.clone();
    cx.new(|cx| GpuiPersonPage::new(person_id, place, services, actions, window, cx))
}

impl<H: LibrarySessionHandle + LibraryCalls, I: ImageCore> Render for LibraryView<H, I> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let heading = self.heading(window, cx);
        // The lists and pages are cached, so that a change that only the heading shows does not
        // render them again. A cached albums view leaves the grid's open page undrawn after its
        // reads answer.
        let size = || StyleRefinement::default().size_full();
        let content = match &self.shown {
            Shown::Albums => AnyView::from(self.albums.clone()).into_any_element(),
            Shown::People(_, view) => view.clone().cached(size()).into_any_element(),
            Shown::Page(_, page) => page.view.clone().cached(size()).into_any_element(),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(heading)
            .child(div().flex_1().min_h_0().child(content))
    }
}
