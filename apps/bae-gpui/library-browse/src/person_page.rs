use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    diagnostics,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgePersonSectionKind,
};
use bae_gpui_bae_kit_services::{ImageCore, PersonReads};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, VirtualRows, VisiblePositions};
use bae_gpui_library_kit::PersonSeeAll;
use bae_gpui_page_heading::PageScroll;
use gpui::{
    canvas, div, list, point, px, size, AnyElement, AnyView, App, AvailableSpace, Context, Entity,
    InteractiveElement, IntoElement, ListState, ParentElement, Pixels, Render, StyleRefinement,
    Styled, Subscription, Window, WindowId,
};

use crate::{
    page_parts::follow_scroll, person_page_reader::PersonPageReader,
    person_section_list::PersonSectionList, GpuiArtistAlbumGrid, GpuiLibraryPage, LibraryPagePlace,
    LibraryPageServices, PersonHeadReader,
};
use rows::Row;
use sidebar::GpuiPersonSidebar;

mod rows;
mod sidebar;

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

/// A section opened to its whole list in the page's place.
pub(crate) struct SeeAll {
    pub(crate) kind: BridgePersonSectionKind,
    pub(crate) rows: VirtualRows<Row>,
}

/// What the page keeps for the person it shows, all of which another person's page replaces.
struct ShownPerson<S: PersonReads, H: ImageCore> {
    person_id: String,
    /// The head, which an editor opened from the page keeps.
    head: Entity<PersonHeadReader>,
    reader: Entity<PersonPageReader>,
    _head_changes: Subscription,
    _reader_changes: Subscription,
    /// The lists of the sections whose rows the page has shown, and while *See all* is open the
    /// list of its section alone.
    lists: Vec<(BridgePersonSectionKind, PersonSectionList)>,
    page: VirtualRows<Row>,
    see_all: Option<SeeAll>,
    bio_expanded: bool,
    sidebar: Entity<GpuiPersonSidebar<S, H>>,
}

impl<S: PersonReads, H: ImageCore> ShownPerson<S, H> {
    /// Start the reads of the page of `person_id`.
    fn open(
        services: &LibraryPageServices<S, H>,
        person_id: String,
        window: WindowId,
        cx: &mut Context<GpuiPersonPage<S, H>>,
    ) -> Self {
        let head = PersonHeadReader::open(services, person_id.clone(), window, cx);
        let _head_changes = cx.observe(&head, |_, _, cx| cx.notify());
        let reader = PersonPageReader::open(services, &person_id, window, cx);
        let _reader_changes = cx.observe(&reader, |page, _, cx| page.reader_changed(cx));
        let sidebar = GpuiPersonSidebar::new(services, cx.weak_entity(), reader.clone(), cx);
        let page = VirtualRows::new(OVERDRAW);
        follow_scroll(page.list(), cx, GpuiPersonPage::scrolled);
        Self {
            person_id,
            head,
            reader,
            _head_changes,
            _reader_changes,
            lists: Vec::new(),
            page,
            see_all: None,
            bio_expanded: false,
            sidebar,
        }
    }

    /// The list that fills the card: See all's, else the preview's.
    fn shown_list(&self) -> &ListState {
        self.see_all.as_ref().map_or(self.page.list(), |see_all| see_all.rows.list())
    }
}

/// A person's page: the header, the bio, the sections with their first rows, and beside them
/// the page's menu and the person's links. *See all* shows one section's whole list in the
/// page's place.
pub struct GpuiPersonPage<S: PersonReads, H: ImageCore> {
    services: LibraryPageServices<S, H>,
    place: LibraryPagePlace,
    actions: PersonPageActions,
    window: WindowId,
    columns: Option<Columns>,
    scroll: PageScroll,
    shown: ShownPerson<S, H>,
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
        cx.observe(&services.browse, |page, _, cx| page.follow_see_all(cx)).detach();
        cx.observe(services.pictures.strings(), |page, _, cx| page.words_changed(cx)).detach();
        cx.observe(services.pictures.theme(), |_, _, cx| cx.notify()).detach();
        let scroll = PageScroll::appeared(&services.scrolls, px(0.), true, cx);
        let shown = ShownPerson::open(&services, person_id, window, cx);
        let mut page = Self { services, place, actions, window, columns: None, scroll, shown };
        page.follow_see_all(cx);
        page
    }

    /// Show the page of `person_id`, releasing the reads of the person shown before.
    pub fn show(&mut self, person_id: String, cx: &mut Context<Self>) {
        if person_id == self.shown.person_id {
            return;
        }
        self.shown = ShownPerson::open(&self.services, person_id, self.window, cx);
        self.scroll.moved(px(0.), cx);
        if let Some(columns) = self.columns {
            self.open_sections(columns.preview, cx);
        }
        self.follow_see_all(cx);
        cx.notify();
    }

    /// The words changed, and with them perhaps the device's language, which the bio and links
    /// are read for.
    fn words_changed(&mut self, cx: &mut Context<Self>) {
        let (services, person_id, window) = (&self.services, &self.shown.person_id, self.window);
        self.shown
            .reader
            .update(cx, |reader, cx| reader.follow_language(services, person_id, window, cx));
        cx.notify();
    }

    fn open_sections(&mut self, tiles_per_row: usize, cx: &mut Context<Self>) {
        let (services, person_id, window) = (&self.services, &self.shown.person_id, self.window);
        self.shown.reader.update(cx, |reader, cx| {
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

    /// Open or close *See all* as the Library's session says.
    fn follow_see_all(&mut self, cx: &mut Context<Self>) {
        let asked = self
            .services
            .browse
            .read(cx)
            .see_all()
            .filter(|see_all| see_all.person_id == self.shown.person_id)
            .map(|see_all| see_all.section.clone());
        if asked.as_ref() == self.shown.see_all.as_ref().map(|see_all| &see_all.kind) {
            return;
        }
        self.shown.see_all = asked.map(|kind| {
            // A list with a live count shows the whole view; the others end.
            let kept = self.list_index(&kind).map(|index| self.shown.lists.remove(index));
            self.shown.lists =
                kept.filter(|(_, list)| list.has_live_count(cx)).into_iter().collect();
            if self.shown.lists.is_empty() {
                self.start_list(&kind, cx);
            }
            let rows = VirtualRows::new(OVERDRAW);
            follow_scroll(rows.list(), cx, Self::scrolled);
            SeeAll { kind, rows }
        });
        if self.shown.see_all.is_none() {
            self.shown.lists.clear();
        }
        let offset = -self.shown.shown_list().scroll_px_offset_for_scrollbar().y;
        self.scroll.moved(offset, cx);
        cx.notify();
    }

    fn scrolled(&mut self, cx: &mut Context<Self>) {
        let offset = -self.shown.shown_list().scroll_px_offset_for_scrollbar().y;
        self.scroll.moved(offset, cx);
    }

    /// Start the list of the section `kind`.
    fn start_list(&mut self, kind: &BridgePersonSectionKind, cx: &mut Context<Self>) {
        let list = PersonSectionList::open(
            &self.services,
            &self.shown.person_id,
            kind,
            cx,
            Self::list_failed,
        );
        self.shown.lists.push((kind.clone(), list));
    }

    pub(crate) fn list_index(&self, kind: &BridgePersonSectionKind) -> Option<usize> {
        self.shown.lists.iter().position(|(other, _)| other == kind)
    }

    /// The failure of the first read of the list of `kind`, if the list is open.
    pub(crate) fn section_error(
        &self,
        kind: &BridgePersonSectionKind,
        cx: &App,
    ) -> Option<BridgeError> {
        self.list_index(kind).and_then(|index| self.shown.lists[index].1.initial_error(cx))
    }

    /// Positions of a preview section came into view: read them, starting the section's list
    /// if it has none.
    fn section_visible(
        &mut self,
        kind: BridgePersonSectionKind,
        positions: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if self.shown.see_all.is_some() {
            return;
        }
        if self.list_index(&kind).is_none() {
            self.start_list(&kind, cx);
        }
        let index = self.list_index(&kind).expect("the section's list was just opened");
        self.shown.lists[index].1.set_visible(positions, cx);
    }

    /// Whether the list of `kind` is open and core counts no rows in it.
    pub(crate) fn section_counts_nothing(&self, kind: &BridgePersonSectionKind, cx: &App) -> bool {
        self.list_index(kind).is_some_and(|index| self.shown.lists[index].1.counts_nothing(cx))
    }

    /// The sections, the bio or the links arrived. A preview section that the person no longer
    /// has left the page, and its list ends; See all keeps its list, which shows that nothing is
    /// left.
    fn reader_changed(&mut self, cx: &mut Context<Self>) {
        if self.shown.see_all.is_none() {
            if let Some(sections) = self.shown.reader.read(cx).sections() {
                self.shown
                    .lists
                    .retain(|(kind, _)| sections.iter().any(|section| section.kind == *kind));
            }
        }
        cx.notify();
    }

    /// A list's read failed after its rows arrived.
    fn list_failed(&mut self, error: &BridgeError, cx: &mut Context<Self>) {
        self.services.pictures.show_error(self.window, error, cx);
    }

    pub(crate) fn open_see_all(&self, kind: BridgePersonSectionKind, cx: &mut App) {
        let see_all = PersonSeeAll { person_id: self.shown.person_id.clone(), section: kind };
        self.services.browse.update(cx, |browse, cx| browse.open_see_all(see_all, cx));
    }

    /// *Edit…* over the person the library still holds.
    pub(crate) fn edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let head = self.shown.head.clone();
        if head.read(cx).value().is_none() {
            return self.person_disappeared(cx);
        }
        (self.actions.edit)(head, window, cx);
    }

    /// *Merge…* over the person the library still holds.
    pub(crate) fn merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let head = self.shown.head.read(cx).value();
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
        self.services.pictures.show_error(self.window, &error, cx);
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
        // No rows report before the sections arrive.
        let Some(sections) = self.shown.reader.read(cx).sections() else {
            return Rc::default();
        };
        let reporters = sections.iter().map(|section| {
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
        let kind = self.shown.see_all.as_ref().expect("See all is open").kind.clone();
        let index = self.list_index(&kind).expect("See all has its list");
        let page = cx.weak_entity();
        let count = self.shown.lists[index].1.position_count(cx);
        let read = kind.clone();
        let positions = VisiblePositions::new(count, move |data, cx| {
            // A released page, or one that left the whole list, has nothing to read.
            drop(page.update(cx, |page, cx| {
                if let Some(index) = page.list_index(&read) {
                    page.shown.lists[index].1.set_visible(data.positions, cx);
                }
            }));
        });
        (kind, positions)
    }

    /// The heading of the section whose rows are under the card's top, held there until the
    /// next heading pushes it out.
    fn pinned_heading(&self, cx: &mut Context<Self>) -> AnyElement {
        let headings: Vec<(usize, BridgePersonSectionKind)> = self
            .shown
            .page
            .rows()
            .iter()
            .enumerate()
            .filter_map(|(index, row)| match row {
                Row::Heading(kind) => Some((index, kind.clone())),
                _ => None,
            })
            .collect();
        let state = self.shown.page.list().clone();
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

    /// The sidebar, placed beside the preview's rows and scrolling with them.
    fn placed_sidebar(&self, direction: TextDirection) -> impl IntoElement {
        let list = self.shown.page.list().clone();
        let sidebar = AnyView::from(self.shown.sidebar.clone());
        canvas(
            move |bounds, window, cx| {
                let top =
                    bounds.top() + GpuiLibraryPage::INSET + list.scroll_px_offset_for_scrollbar().y;
                let left = match direction {
                    TextDirection::LeftToRight => bounds.right() - GpuiLibraryPage::INSET - SIDEBAR,
                    TextDirection::RightToLeft => bounds.left() + GpuiLibraryPage::INSET,
                };
                let style = StyleRefinement::default().w(SIDEBAR).h(bounds.size.height);
                let mut element = sidebar.cached(style).into_any_element();
                let space = size(
                    AvailableSpace::Definite(SIDEBAR),
                    AvailableSpace::Definite(bounds.size.height),
                );
                element.prepaint_as_root(point(left, top), space, window, cx);
                element
            },
            |_, mut element, window, cx| element.paint(window, cx),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

impl<S: PersonReads, H: ImageCore> Render for GpuiPersonPage<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.pictures.theme().read(cx).theme();
        let direction = TextDirection::translated(self.services.pictures.strings().read(cx));
        // The page's words are in the primary text color wherever a part sets none.
        let card = div()
            .size_full()
            .relative()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(self.measure(cx));
        let whole = self.shown.see_all.is_some().then(|| self.see_all_rows(cx));
        let card = if let Some((see_all, rows)) = self.shown.see_all.as_mut().zip(whole) {
            see_all.rows.lay_out(rows);
            let state = see_all.rows.list().clone();
            let reporter = self.see_all_reporter(cx);
            card.child(self.list_element(&state, Rc::new(vec![reporter]), cx))
        } else if self.shown.head.read(cx).value().is_some() {
            let rows = self.preview_rows(cx);
            self.shown.page.lay_out(rows);
            let state = self.shown.page.list().clone();
            let reporters = self.reporters(cx);
            let rows = self.list_element(&state, reporters, cx);
            card.child(self.placed_sidebar(direction))
                .child(div().size_full().tab_group().tab_index(2).child(rows))
                .child(self.pinned_heading(cx))
        } else {
            // The clear card keeps its place while no head has arrived.
            card
        };
        GpuiLibraryPage { place: self.place, theme, direction }.element(card)
    }
}
