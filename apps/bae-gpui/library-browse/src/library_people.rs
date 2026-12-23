use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeArtistSummary, BridgeComposerSummary, BridgeConfig, BridgeError, BridgeImageRef,
    ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    error_details_alert, view_work_counter::ViewWorkCounter, GpuiErrorDetailsText, GpuiNotice,
    NoticeAction, NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening, Presentations,
};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_library_kit::{
    GpuiLibraryRow, LibraryBrowseSession, LibraryEmptyState, LibraryRowAction, LibraryRowFace,
    LibraryRowPicture, LibraryRowPlace, LibraryRowPress, LibraryRowShown, PersonList,
};
use bae_gpui_page_heading::LibraryPageScrolls;
use bae_gpui_services::{
    kept_scroll::KeptScroll,
    ui_store::{LibraryBrowserMode, UiStore},
};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, ElementId, Entity, FocusHandle,
    IntoElement, ParentElement, Render, SharedString, Styled, Window,
};

use crate::{
    browse_list::{BrowseList, RowBuilder},
    browse_split::GpuiBrowseSplit,
    GpuiLibraryPage, LibraryPagePlace,
};

/// The Library's artists view.
pub type GpuiLibraryArtists = GpuiLibraryPeople<BridgeArtistSummary>;
/// The Library's composers view.
pub type GpuiLibraryComposers = GpuiLibraryPeople<BridgeComposerSummary>;

/// What the artists or composers view shows of each person, and where the session keeps what
/// the view shows.
pub trait BrowseSummaryDisplay: Sized + 'static {
    /// The mode of the Library that lists these people.
    const MODE: LibraryBrowserMode;
    fn person_id(&self) -> &str;
    fn name(&self) -> &str;
    fn image(&self) -> Option<&BridgeImageRef>;
    /// The view's name, which its card shows until a person is picked.
    fn view_name(strings: &Strings) -> SharedString;
    /// Start the list's reads, and return the list.
    fn open(session: &Entity<LibraryBrowseSession>, cx: &mut App) -> Entity<PersonList<Self>>;
    fn kept_scroll(session: &LibraryBrowseSession) -> &Rc<RefCell<KeptScroll<String>>>;
    /// The person picked in the list.
    fn picked(session: &LibraryBrowseSession) -> Option<&str>;
    fn pick(
        session: &mut LibraryBrowseSession,
        person_id: String,
        cx: &mut Context<LibraryBrowseSession>,
    );
}

impl BrowseSummaryDisplay for BridgeArtistSummary {
    const MODE: LibraryBrowserMode = LibraryBrowserMode::Artists;

    fn person_id(&self) -> &str {
        &self.person_id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn image(&self) -> Option<&BridgeImageRef> {
        self.image.as_ref()
    }

    fn view_name(strings: &Strings) -> SharedString {
        text!(strings, Localizable, "Artists").into_owned().into()
    }

    fn open(session: &Entity<LibraryBrowseSession>, cx: &mut App) -> Entity<PersonList<Self>> {
        let (slot, list) = session.read(cx).artists();
        let (slot, list) = (slot.clone(), list.clone());
        slot.update(cx, |slot, cx| slot.show(cx));
        list
    }

    fn kept_scroll(session: &LibraryBrowseSession) -> &Rc<RefCell<KeptScroll<String>>> {
        session.artists_scroll()
    }

    fn picked(session: &LibraryBrowseSession) -> Option<&str> {
        session.selected_artist_id()
    }

    fn pick(
        session: &mut LibraryBrowseSession,
        person_id: String,
        cx: &mut Context<LibraryBrowseSession>,
    ) {
        session.select_artist(person_id, cx);
    }
}

impl BrowseSummaryDisplay for BridgeComposerSummary {
    const MODE: LibraryBrowserMode = LibraryBrowserMode::Composers;

    fn person_id(&self) -> &str {
        &self.person_id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn image(&self) -> Option<&BridgeImageRef> {
        self.image.as_ref()
    }

    fn view_name(strings: &Strings) -> SharedString {
        text!(strings, Localizable, "Composers").into_owned().into()
    }

    fn open(session: &Entity<LibraryBrowseSession>, cx: &mut App) -> Entity<PersonList<Self>> {
        let (slot, list) = session.read(cx).composers();
        let (slot, list) = (slot.clone(), list.clone());
        slot.update(cx, |slot, cx| slot.show(cx));
        list
    }

    fn kept_scroll(session: &LibraryBrowseSession) -> &Rc<RefCell<KeptScroll<String>>> {
        session.composers_scroll()
    }

    fn picked(session: &LibraryBrowseSession) -> Option<&str> {
        session.selected_composer_id()
    }

    fn pick(
        session: &mut LibraryBrowseSession,
        person_id: String,
        cx: &mut Context<LibraryBrowseSession>,
    ) {
        session.select_composer(person_id, cx);
    }
}

/// The stores of the open library that the view shows and changes.
pub struct LibraryPeopleStores {
    session: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    config: Entity<BridgeConfig>,
    scrolls: Entity<LibraryPageScrolls>,
    stack: Entity<Presentations>,
}

impl LibraryPeopleStores {
    pub fn new(
        session: Entity<LibraryBrowseSession>,
        ui: Entity<UiStore>,
        config: Entity<BridgeConfig>,
        scrolls: Entity<LibraryPageScrolls>,
        stack: Entity<Presentations>,
    ) -> Self {
        Self { session, ui, config, scrolls, stack }
    }
}

/// What the view draws with.
pub struct LibraryPeopleLook<H> {
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl<H> LibraryPeopleLook<H> {
    pub fn new(
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
    ) -> Self {
        Self { images, strings, theme }
    }
}

type DetailBuilder = Box<dyn Fn(&str, &mut Window, &mut App) -> AnyView>;
type OpenKeySettings = Box<dyn Fn(&mut Window, &mut App)>;

/// What the view asks of the view that hosts it.
pub struct LibraryPeopleHost {
    detail: DetailBuilder,
    open_key_settings: OpenKeySettings,
}

impl LibraryPeopleHost {
    /// `detail` builds the page of the picked person, and `open_key_settings` opens the
    /// settings where a person adds their Discogs key.
    pub fn new(
        detail: impl Fn(&str, &mut Window, &mut App) -> AnyView + 'static,
        open_key_settings: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self { detail: Box::new(detail), open_key_settings: Box::new(open_key_settings) }
    }
}

/// The artists or composers view: the list beside the page of the person picked in it, or what
/// stands in their place when the list can't be read or has nobody.
pub struct GpuiLibraryPeople<Row: BrowseSummaryDisplay> {
    session: Entity<LibraryBrowseSession>,
    list: Entity<PersonList<Row>>,
    browse: Entity<BrowseList<Row>>,
    empty: Entity<LibraryEmptyState>,
    build_detail: DetailBuilder,
    /// The picked person's page, built once for each pick.
    detail: Option<(String, AnyView)>,
    full_width: bool,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    retry_focus: FocusHandle,
    details_focus: FocusHandle,
}

impl<Row: BrowseSummaryDisplay> GpuiLibraryPeople<Row> {
    pub fn new<H: ImageCore>(
        stores: LibraryPeopleStores,
        look: LibraryPeopleLook<H>,
        host: LibraryPeopleHost,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let LibraryPeopleStores { session, ui, config, scrolls, stack } = stores;
        let LibraryPeopleLook { images, strings, theme } = look;
        let list = Row::open(&session, cx);
        let kept = Row::kept_scroll(session.read(cx)).clone();
        let row = row_builder(&list, &session, images, &strings, &theme);
        let browse = cx.new(|cx| BrowseList::new(list.clone(), kept, row, &scrolls, cx));
        let empty = cx.new(|cx| {
            LibraryEmptyState::new(
                Row::MODE,
                session.clone(),
                ui,
                config.clone(),
                strings.clone(),
                theme.clone(),
                host.open_key_settings,
                cx,
            )
        });
        cx.observe(&list, |_, _, cx| cx.notify()).detach();
        cx.observe_in(&session, window, |view, _, window, cx| view.follow_pick(window, cx))
            .detach();
        cx.observe(&config, |view, config, cx| {
            let full_width = config.read(cx).library_full_width;
            if view.full_width != full_width {
                view.full_width = full_width;
                cx.notify();
            }
        })
        .detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let mut view = Self {
            session,
            list,
            browse,
            empty,
            build_detail: host.detail,
            detail: None,
            full_width: config.read(cx).library_full_width,
            stack,
            strings,
            theme,
            retry_focus: cx.focus_handle(),
            details_focus: cx.focus_handle(),
        };
        view.follow_pick(window, cx);
        view
    }

    /// Build the page of the person now picked, when it is another one.
    fn follow_pick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = Row::picked(self.session.read(cx));
        if picked == self.detail.as_ref().map(|(person_id, _)| person_id.as_str()) {
            return;
        }
        let picked = picked.map(str::to_owned);
        self.detail = picked.map(|person_id| {
            let page = (self.build_detail)(&person_id, window, cx);
            (person_id, page)
        });
        cx.notify();
    }

    /// The notice of a first read that failed, in the view's place.
    fn failure(&self, error: &BridgeError, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let strings = self.strings.read(cx);
        let title = SharedString::from(
            text!(strings, Localizable, "Could not read your library").into_owned(),
        );
        let heading =
            NoticeHeading::Titled { title: title.clone(), advice: None, listed: Vec::new() };
        let mut notice = GpuiNotice::new(
            "library-people-failure",
            heading,
            StatusTone::Danger,
            NoticeLook::Centered(Default::default()),
        );
        if let Some(shown) = error.display_error(strings) {
            let list = self.list.clone();
            notice.action = NoticeAction::retry(
                &shown,
                "library-people-retry",
                &self.retry_focus,
                strings,
                move |_, cx| list.update(cx, |list, cx| list.retry(cx)),
            );
            if GpuiErrorDetailsText::from_failure(&shown, &title).is_some() {
                let (stack, strings) = (self.stack.clone(), self.strings.clone());
                notice.details = Some(NoticeDetails {
                    opening: NoticeOpening::Button,
                    focus: self.details_focus.clone(),
                    tab_stop: true,
                    open: Rc::new(move |window, cx| {
                        let alert = strings.update(cx, |strings, _| {
                            error_details_alert(&shown, title.clone(), None, strings)
                        });
                        if let Some(alert) = alert {
                            stack.update(cx, |stack, cx| {
                                stack.open_alert(alert, window, cx);
                            });
                        }
                    }),
                });
            }
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .child(notice.element(theme, strings, cx))
            .into_any_element()
    }
}

/// The rows of `list`, each the person its query returned at its position, or the loading row
/// until that one arrives.
fn row_builder<Row: BrowseSummaryDisplay, H: ImageCore>(
    list: &Entity<PersonList<Row>>,
    session: &Entity<LibraryBrowseSession>,
    images: ImageStore<H>,
    strings: &Entity<Strings>,
    theme: &Entity<GpuiWindowTheme>,
) -> RowBuilder {
    let (list, session) = (list.clone(), session.clone());
    let (strings, theme) = (strings.clone(), theme.clone());
    Rc::new(move |position, window, cx| {
        let person = list.read(cx).row(position).map(|row| {
            let id = SharedString::from(row.person_id().to_owned());
            let name = SharedString::from(row.name().to_owned());
            (id, name, row.image().cloned())
        });
        let (id, face) = match person {
            None => (ElementId::from(("person-loading", position)), LibraryRowFace::Loading),
            Some((person_id, name, image)) => {
                let id = ElementId::from(person_id.clone());
                let focus = window
                    .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                let selected = Row::picked(session.read(cx)) == Some(&*person_id);
                let session = session.clone();
                let perform = Rc::new(move |_: &mut Window, cx: &mut App| {
                    let person_id = person_id.to_string();
                    session.update(cx, |session, cx| Row::pick(session, person_id, cx));
                });
                let shown = LibraryRowShown {
                    picture: LibraryRowPicture::Cover(image),
                    title: name,
                    subtitle: None,
                    chip: None,
                    action: LibraryRowAction::Opens(LibraryRowPress { perform, focus }),
                    selected,
                    dropping: false,
                };
                (id, LibraryRowFace::Shown(shown))
            }
        };
        let row = GpuiLibraryRow { id, face, place: LibraryRowPlace::List };
        let theme = theme.read(cx).theme();
        strings.update(cx, |strings, cx| {
            row.load(ImageTurn::Visible, &images, theme, strings, window, cx)
        })
    })
}

impl<Row: BrowseSummaryDisplay> Render for GpuiLibraryPeople<Row> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let list = self.list.read(cx);
        if let Some(error) = list.initial_error().cloned() {
            return self.failure(&error, theme, cx);
        }
        if list.count().is_some() && list.position_count() == 0 {
            return self.empty.clone().into_any_element();
        }
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let detail = match &self.detail {
            Some((_, page)) => page.clone().into_any_element(),
            None => {
                let pane = GpuiContentUnavailable {
                    title: Row::view_name(strings),
                    description: None,
                    actions: Vec::new(),
                };
                div()
                    .size_full()
                    .p(GpuiLibraryPage::INSET)
                    .child(pane.element(theme, cx))
                    .into_any_element()
            }
        };
        let card = GpuiLibraryPage { place: LibraryPagePlace::BesideList, theme, direction };
        GpuiBrowseSplit { full_width: self.full_width, direction }
            .element(self.browse.clone(), card.element(detail))
    }
}
