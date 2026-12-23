use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    diagnostics,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgePersonSectionKind, BridgeWebLink,
};
use bae_gpui_bae_kit_services::{ImageCore, PersonReads};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, AlertAnswer, AlertButtonRole, AlertRequest,
    VisiblePositions, WindowAction,
};
use bae_gpui_library_kit::PersonSeeAll;
use bae_gpui_page_heading::PageScroll;
use bae_gpui_services::web_links::WebLinkError;
use gpui::{
    canvas, div, list, px, size, AnyElement, App, AvailableSpace, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, ListAlignment, ListState, ParentElement, Pixels, Render,
    SharedString, Styled, Subscription, Window, WindowId,
};
use url::Url;

use crate::{
    person_page_reader::PersonPageReader, person_section_list::PersonSectionList,
    GpuiArtistAlbumGrid, GpuiLibraryPage, LibraryPagePlace, LibraryPageServices, PersonHeadReader,
};
use rows::Row;

mod rows;

/// The width of the column the page's menu and links are in.
pub(crate) const SIDEBAR: Pixels = px(174.);
/// How far beyond the viewport the page builds its rows.
const OVERDRAW: Pixels = px(200.);

/// The person that *Merge…* starts from.
pub struct PersonToMerge {
    pub person_id: String,
    pub name: String,
}

/// What the person page's menu opens, which the page's host presents.
pub struct PersonPageActions {
    /// *Edit…*, with the live read of the head, which the editor keeps.
    pub edit: EditPerson,
    pub merge: MergePerson,
}

type EditPerson = Box<dyn Fn(Entity<PersonHeadReader>, &mut Window, &mut App)>;
type MergePerson = Box<dyn Fn(PersonToMerge, &mut Window, &mut App)>;

/// How many tiles a row holds in the page's column, beside the sidebar, and in the whole card,
/// which *See all* uses.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Columns {
    pub(crate) preview: usize,
    pub(crate) full: usize,
}

impl Columns {
    /// The columns of a card `width` wide, none before the card has room for one.
    fn within(width: Pixels) -> Option<Self> {
        let full = width - GpuiLibraryPage::INSET * 2.;
        let preview = full - SIDEBAR - ThemeSpace::PAGE;
        (preview > px(0.)).then(|| Self {
            preview: GpuiArtistAlbumGrid::new(preview).columns(),
            full: GpuiArtistAlbumGrid::new(full).columns(),
        })
    }
}

/// A virtual list and the rows it shows.
pub(crate) struct Rows {
    pub(crate) list: ListState,
    pub(crate) rows: Vec<Row>,
}

impl Rows {
    fn new() -> Self {
        Self { list: ListState::new(0, ListAlignment::Top, OVERDRAW), rows: Vec::new() }
    }

    /// Give the list `rows`, keeping its place and the rows that did not change.
    fn lay_out(&mut self, rows: Vec<Row>) {
        if rows == self.rows {
            return;
        }
        let before = self.rows.iter().zip(&rows).take_while(|(old, new)| old == new).count();
        let after = self.rows[before..]
            .iter()
            .rev()
            .zip(rows[before..].iter().rev())
            .take_while(|(old, new)| old == new)
            .count();
        self.list.splice(before..self.rows.len() - after, rows.len() - before - after);
        self.rows = rows;
    }
}

/// A section opened to its whole list in the page's place.
pub(crate) struct SeeAll {
    pub(crate) kind: BridgePersonSectionKind,
    pub(crate) rows: Rows,
}

/// A person's page: the header, the bio, the sections with their first rows, and beside them
/// the page's menu and the person's links. *See all* shows one section's whole list in the
/// page's place.
pub struct GpuiPersonPage<S: PersonReads, H: ImageCore> {
    services: LibraryPageServices<S, H>,
    place: LibraryPagePlace,
    actions: PersonPageActions,
    window: WindowId,
    person_id: String,
    /// The head, which an editor opened from the page keeps.
    head: Entity<PersonHeadReader>,
    head_changes: Subscription,
    reader: Entity<PersonPageReader>,
    reader_changes: Subscription,
    columns: Option<Columns>,
    /// The lists of the sections whose rows the page has shown, and while *See all* is open the
    /// list of its section alone.
    lists: Vec<(BridgePersonSectionKind, PersonSectionList)>,
    /// The failures after a list showed, which the person has seen.
    reported: Vec<BridgeError>,
    page: Rows,
    see_all: Option<SeeAll>,
    bio_expanded: bool,
    /// The address of the link that the browser did not open, until the next press.
    link_failure: Option<(String, WebLinkError)>,
    menu_focus: FocusHandle,
    scroll: PageScroll,
}

impl<S: PersonReads, H: ImageCore> GpuiPersonPage<S, H> {
    pub fn new(
        person_id: String,
        place: LibraryPagePlace,
        services: LibraryPageServices<S, H>,
        actions: PersonPageActions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let window = window.window_handle().window_id();
        let head = PersonHeadReader::open(&services, person_id.clone(), window, cx);
        let head_changes = cx.observe(&head, |_, _, cx| cx.notify());
        let reader = PersonPageReader::open(&services, &person_id, window, cx);
        let reader_changes = cx.observe(&reader, |page, _, cx| page.reader_changed(cx));
        cx.observe(&services.browse, |page, _, cx| page.follow_see_all(cx)).detach();
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        let scroll = PageScroll::appeared(&services.scrolls, px(0.), true, cx);
        let page = Rows::new();
        follow_scroll(&page.list, cx);
        let mut page = Self {
            services,
            place,
            actions,
            window,
            person_id,
            head,
            head_changes,
            reader,
            reader_changes,
            columns: None,
            lists: Vec::new(),
            reported: Vec::new(),
            page,
            see_all: None,
            bio_expanded: false,
            link_failure: None,
            menu_focus: cx.focus_handle(),
            scroll,
        };
        page.follow_see_all(cx);
        page
    }

    /// Show the page of `person_id`, releasing the reads of the person shown before.
    pub fn show(&mut self, person_id: String, cx: &mut Context<Self>) {
        if person_id == self.person_id {
            return;
        }
        self.reader.update(cx, |reader, _| reader.close());
        self.head = PersonHeadReader::open(&self.services, person_id.clone(), self.window, cx);
        self.head_changes = cx.observe(&self.head, |_, _, cx| cx.notify());
        self.reader = PersonPageReader::open(&self.services, &person_id, self.window, cx);
        self.reader_changes = cx.observe(&self.reader, |page, _, cx| page.reader_changed(cx));
        self.person_id = person_id;
        self.lists.clear();
        self.reported.clear();
        self.see_all = None;
        self.bio_expanded = false;
        self.link_failure = None;
        self.page = Rows::new();
        follow_scroll(&self.page.list, cx);
        self.scroll.moved(px(0.), cx);
        if let Some(columns) = self.columns {
            self.open_sections(columns.preview, cx);
        }
        self.follow_see_all(cx);
        cx.notify();
    }

    fn open_sections(&mut self, tiles_per_row: usize, cx: &mut Context<Self>) {
        let (services, person_id, window) = (&self.services, &self.person_id, self.window);
        self.reader.update(cx, |reader, cx| {
            reader.open_sections(services, person_id, tiles_per_row as u64, window, cx)
        });
    }

    /// The card took the width of `columns`.
    fn measured(&mut self, columns: Columns, cx: &mut Context<Self>) {
        if self.columns == Some(columns) {
            return;
        }
        if self.columns.map(|columns| columns.preview) != Some(columns.preview) {
            self.open_sections(columns.preview, cx);
        }
        self.columns = Some(columns);
        cx.notify();
    }

    /// The head, the text or the sections changed. A section the page no longer has ends its
    /// list.
    fn reader_changed(&mut self, cx: &mut Context<Self>) {
        let reader = self.reader.read(cx);
        let sections = reader.sections();
        if !sections.is_empty() {
            // See all keeps its list when the page no longer has its section.
            let see_all = self.see_all.as_ref().map(|see_all| &see_all.kind);
            self.lists.retain(|(kind, _)| {
                see_all == Some(kind) || sections.iter().any(|section| section.kind == *kind)
            });
        }
        cx.notify();
    }

    /// Open or close *See all* as the Library's session says.
    fn follow_see_all(&mut self, cx: &mut Context<Self>) {
        let asked = self
            .services
            .browse
            .read(cx)
            .see_all()
            .filter(|see_all| see_all.person_id == self.person_id)
            .map(|see_all| see_all.section.clone());
        if asked.as_ref() == self.see_all.as_ref().map(|see_all| &see_all.kind) {
            return;
        }
        self.see_all = asked.map(|kind| {
            // A list with a live count shows the whole view; the others end.
            let kept = self.list_index(&kind).map(|index| self.lists.remove(index).1);
            let list = match kept.filter(|list| list.has_live_count(cx)) {
                Some(list) => list,
                None => PersonSectionList::open(
                    &self.services,
                    &self.person_id,
                    &kind,
                    cx,
                    Self::list_changed,
                ),
            };
            self.lists = vec![(kind.clone(), list)];
            let rows = Rows::new();
            follow_scroll(&rows.list, cx);
            SeeAll { kind, rows }
        });
        if self.see_all.is_none() {
            self.lists.clear();
        }
        let list = self.see_all.as_ref().map_or(&self.page.list, |see_all| &see_all.rows.list);
        let offset = -list.scroll_px_offset_for_scrollbar().y;
        self.scroll.moved(offset, cx);
        cx.notify();
    }

    pub(crate) fn list_index(&self, kind: &BridgePersonSectionKind) -> Option<usize> {
        self.lists.iter().position(|(other, _)| other == kind)
    }

    /// The failure of the first read of the list of `kind`, if the list is open.
    pub(crate) fn section_error(
        &self,
        kind: &BridgePersonSectionKind,
        cx: &App,
    ) -> Option<BridgeError> {
        self.list_index(kind).and_then(|index| self.lists[index].1.initial_error(cx))
    }

    /// Positions of a preview section came into view: read them, starting the section's list
    /// if it has none.
    fn section_visible(
        &mut self,
        kind: BridgePersonSectionKind,
        positions: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if self.see_all.is_some() {
            return;
        }
        if self.list_index(&kind).is_none() {
            let list = PersonSectionList::open(
                &self.services,
                &self.person_id,
                &kind,
                cx,
                Self::list_changed,
            );
            self.lists.push((kind.clone(), list));
        }
        let index = self.list_index(&kind).expect("the section's list was just opened");
        self.lists[index].1.set_visible(positions, cx);
    }

    /// A list changed: show a failure that came after its rows.
    fn list_changed(&mut self, cx: &mut Context<Self>) {
        let failed: Vec<BridgeError> =
            self.lists.iter().filter_map(|(_, list)| list.later_error(cx)).collect();
        for error in &failed {
            if !self.reported.contains(error) {
                self.services.show_error(self.window, error, cx);
            }
        }
        self.reported = failed;
        cx.notify();
    }

    pub(crate) fn open_see_all(&self, kind: BridgePersonSectionKind, cx: &mut App) {
        let see_all = PersonSeeAll { person_id: self.person_id.clone(), section: kind };
        self.services.browse.update(cx, |browse, cx| browse.open_see_all(see_all, cx));
    }

    /// *Edit…* over the person the library still holds.
    pub(crate) fn edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let head = self.head.clone();
        if head.read(cx).value().is_none() {
            return self.person_disappeared(cx);
        }
        (self.actions.edit)(head, window, cx);
    }

    /// *Merge…* over the person the library still holds.
    pub(crate) fn merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let head = self.head.read(cx).value();
        let Some(person) = head.map(|head| PersonToMerge {
            person_id: head.person_id.clone(),
            name: head.name.clone(),
        }) else {
            return self.person_disappeared(cx);
        };
        (self.actions.merge)(person, window, cx);
    }

    fn person_disappeared(&mut self, cx: &mut Context<Self>) {
        diagnostics::warn_person_gone();
        let error = BridgeError::diagnostic(
            BridgeErrorCategory::ChangedMeanwhile,
            "The person disappeared while the menu was open.",
        );
        self.services.show_error(self.window, &error, cx);
    }

    /// Open a link to a site core names at once, and ask before any other.
    pub(crate) fn request_link(
        &mut self,
        link: BridgeWebLink,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if link.opens_at_once {
            return self.open_link(&link.url, window, cx);
        }
        let page = cx.weak_entity();
        let url = link.url.clone();
        let open: WindowAction = Rc::new(move |window, cx| {
            // A released page has left the window, and its links with it.
            drop(page.update(cx, |page, cx| page.open_link(&url, window, cx)));
        });
        let alert = open_link_confirmation(&link, self.services.strings.read(cx), open);
        let stack = self.services.stack.clone();
        stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
    }

    /// Open `address` in the browser. A link that does not open says so under its row.
    fn open_link(&mut self, address: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.link_failure = None;
        cx.notify();
        let url = match Url::parse(address) {
            Ok(url) => url,
            Err(error) => {
                diagnostics::report_bug(
                    self.services.reporter.as_ref(),
                    "Open a person's link",
                    format_args!("{address}: {error}"),
                    "A person's link is not a web address",
                );
                self.link_failure = Some((address.to_owned(), WebLinkError::Refused));
                return;
            }
        };
        let opened = (self.services.open_page)(url, window, cx);
        let address = address.to_owned();
        // The browser opens whether or not the page stays.
        cx.spawn(async move |page, cx| {
            if let Err(failure) = opened.await {
                // A released page has no row to say it under.
                drop(page.update(cx, |page, cx| {
                    page.link_failure = Some((address, failure));
                    cx.notify();
                }));
            }
        })
        .detach();
    }

    /// Read the width the card takes, after layout.
    fn measure(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.weak_entity();
        let known = self.columns;
        canvas(
            move |bounds, _, cx| {
                let columns = Columns::within(bounds.size.width);
                if let Some(columns) = columns.filter(|_| columns != known) {
                    cx.defer(move |cx| {
                        // A released page has no columns to keep.
                        drop(page.update(cx, |page, cx| page.measured(columns, cx)));
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// The virtual list of `rows`, each built by the page, with the visible rows of each
    /// section reported to `reporters`.
    fn list_element(
        &self,
        state: &ListState,
        reporters: Rc<Vec<(BridgePersonSectionKind, VisiblePositions)>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page = cx.entity();
        list(state.clone(), move |index, window, cx| {
            page.update(cx, |page, cx| page.row(index, &reporters, window, cx))
        })
        .size_full()
        .into_any_element()
    }

    /// One reporter for each section whose rows the preview shows.
    fn reporters(
        &self,
        cx: &mut Context<Self>,
    ) -> Rc<Vec<(BridgePersonSectionKind, VisiblePositions)>> {
        let reporters = self.reader.read(cx).sections().iter().map(|section| {
            let page = cx.weak_entity();
            let kind = section.kind.clone();
            let reported = kind.clone();
            let positions = VisiblePositions::new(section.shown as usize, move |data, cx| {
                let (kind, positions) = (reported.clone(), data.positions);
                // A released page has no list to read.
                drop(page.update(cx, |page, cx| page.section_visible(kind, positions, cx)));
            });
            (kind, positions)
        });
        Rc::new(reporters.collect())
    }

    /// The reporter of the whole list, to which its rows say what shows.
    fn see_all_reporter(
        &self,
        cx: &mut Context<Self>,
    ) -> (BridgePersonSectionKind, VisiblePositions) {
        let kind = self.see_all.as_ref().expect("See all is open").kind.clone();
        let index = self.list_index(&kind).expect("See all has its list");
        let page = cx.weak_entity();
        let count = self.lists[index].1.position_count(cx);
        let read = kind.clone();
        let positions = VisiblePositions::new(count, move |data, cx| {
            // A released page, or one that left the whole list, has nothing to read.
            drop(page.update(cx, |page, cx| {
                if let Some(index) = page.list_index(&read) {
                    page.lists[index].1.set_visible(data.positions, cx);
                }
            }));
        });
        (kind, positions)
    }

    /// The heading of the section whose rows are under the card's top, held there until the
    /// next heading pushes it out.
    fn pinned_heading(&self, cx: &mut Context<Self>) -> AnyElement {
        let headings: Vec<(usize, BridgePersonSectionKind)> = self
            .page
            .rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| match row {
                Row::Heading(kind) => Some((index, kind.clone())),
                _ => None,
            })
            .collect();
        let state = self.page.list.clone();
        let page = cx.entity();
        let pinned = Rc::new(RefCell::new(None::<AnyElement>));
        let drawn = pinned.clone();
        canvas(
            move |bounds, window, cx| {
                let line = bounds.top() + GpuiLibraryPage::INSET;
                let top = state.logical_scroll_top().item_ix;
                let above = |index: usize| {
                    index < top
                        || state.bounds_for_item(index).is_some_and(|item| item.top() < line)
                };
                let Some(current) = headings.iter().rposition(|(index, _)| above(*index)) else {
                    return;
                };
                let height = rows::heading_height();
                let next =
                    headings.get(current + 1).and_then(|(index, _)| state.bounds_for_item(*index));
                let y = next.map_or(line, |next| line.min(next.top() - height));
                let kind = headings[current].1.clone();
                let width = bounds.size.width;
                let mut element = page.update(cx, |page, cx| {
                    page.held_heading(&kind, y - bounds.top() + height, width, cx)
                });
                let space =
                    size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::MinContent);
                element.prepaint_as_root(bounds.origin, space, window, cx);
                *pinned.borrow_mut() = Some(element);
            },
            move |_, _, window, cx| {
                if let Some(element) = drawn.borrow_mut().as_mut() {
                    element.paint(window, cx);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }
}

/// Keep the heading over the page following the scroll of `list`.
fn follow_scroll<S: PersonReads, H: ImageCore>(
    list: &ListState,
    cx: &mut Context<GpuiPersonPage<S, H>>,
) {
    let page = cx.weak_entity();
    list.set_scroll_handler(move |_, window, cx| {
        let page = page.clone();
        // The list is in the middle of its scroll, which it has to finish before it says
        // where it is.
        window.defer(cx, move |_, cx| {
            drop(page.update(cx, |page, cx| {
                let list =
                    page.see_all.as_ref().map_or(&page.page.list, |see_all| &see_all.rows.list);
                page.scroll.moved(-list.scroll_px_offset_for_scrollbar().y, cx);
            }));
        });
    });
}

/// The alert that asks before a link to another site opens.
fn open_link_confirmation(
    link: &BridgeWebLink,
    strings: &bae_gpui_bae_kit::strings::Strings,
    open: WindowAction,
) -> AlertRequest {
    use bae_gpui_bae_kit::text;
    let answer = |label: std::borrow::Cow<'_, str>, role, choose| AlertAnswer {
        label: label.into_owned().into(),
        role,
        choose,
    };
    let url = link.url.as_str();
    let message: SharedString =
        text!(strings, Localizable, "The link goes to %@", url).into_owned().into();
    AlertRequest {
        title: text!(strings, Localizable, "Open link?").into_owned().into(),
        message: Some(message),
        details: None,
        suppression: None,
        answers: vec![
            answer(text!(strings, Localizable, "Open"), AlertButtonRole::Action, open),
            answer(
                text!(strings, Localizable, "Cancel"),
                AlertButtonRole::Cancel,
                Rc::new(|_, _| ()),
            ),
        ],
        states_failure: false,
        scrim: true,
    }
}

impl<S: PersonReads, H: ImageCore> Render for GpuiPersonPage<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.theme.read(cx).theme();
        let direction = TextDirection::translated(self.services.strings.read(cx));
        // The page's words are in the primary text color wherever a part sets none.
        let card = div()
            .size_full()
            .relative()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(self.measure(cx));
        let whole = self.see_all.is_some().then(|| self.see_all_rows(cx));
        let card = if let Some((see_all, rows)) = self.see_all.as_mut().zip(whole) {
            see_all.rows.lay_out(rows);
            let state = see_all.rows.list.clone();
            let reporter = self.see_all_reporter(cx);
            card.child(self.list_element(&state, Rc::new(vec![reporter]), cx))
        } else if self.head.read(cx).value().is_some() {
            let rows = self.preview_rows(cx);
            self.page.lay_out(rows);
            let state = self.page.list.clone();
            let scrolled = state.scroll_px_offset_for_scrollbar().y;
            let reporters = self.reporters(cx);
            let rows = self.list_element(&state, reporters, cx);
            card.child(self.sidebar(direction, scrolled, cx))
                .child(div().size_full().tab_group().tab_index(2).child(rows))
                .child(self.pinned_heading(cx))
        } else {
            // The clear card keeps its place while no head has arrived.
            card
        };
        GpuiLibraryPage { place: self.place, theme, direction }.element(card)
    }
}
