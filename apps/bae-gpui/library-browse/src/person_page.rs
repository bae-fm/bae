use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiThemeColor, ThemeSpace},
    BridgeError, BridgeListedSection, BridgeListsNotice, BridgePersonSectionKind,
};
use bae_gpui_bae_kit_services::{ImageCore, ListAnchor};
use bae_gpui_bae_kit_store::RingShare;
use bae_gpui_bae_kit_views::{
    keep_anchor, top_anchor, view_work_counter::ViewWorkCounter, PresentationId, VirtualRows,
    VisiblePositions, WindowAction,
};
use bae_gpui_components::GpuiProgressRing;
use bae_gpui_library_kit::PersonSeeAll;
use bae_gpui_page_heading::PageScroll;
use bae_gpui_picture_gallery::GpuiPersonLightbox;
use bae_gpui_services::person_lightbox::{PersonLightbox, ReadFailed};
use gpui::{
    canvas, div, list, point, px, size, AnyElement, AnyView, App, AppContext as _, AvailableSpace,
    Context, Entity, FocusHandle, InteractiveElement, IntoElement, ListState, ParentElement,
    Pixels, Render, StyleRefinement, Styled, Subscription, Window, WindowId,
};

use crate::{
    page_parts::follow_scroll, person_edit::GpuiLibraryPersonEdit,
    person_page_reader::PersonPageReader, person_section_list::PersonSectionList,
    GpuiArtistAlbumGrid, GpuiLibraryPage, LibraryPagePlace, LibraryPageServices, PersonHeadReader,
    PersonPageCore,
};
use rows::Row;
use sidebar::GpuiPersonSidebar;

mod rows;
mod sidebar;

/// The width of the column the page's menu and links are in.
pub(crate) const SIDEBAR: Pixels = px(174.);
/// How far beyond the viewport the page builds its rows.
const OVERDRAW: Pixels = px(200.);

/// What the person page's menu opens, which the page's host presents.
pub struct PersonPageActions {
    pub merge: MergePerson,
}

/// Opens *Merge…* for the person of an id, with the page's read of their head.
type MergePerson = Box<dyn Fn(String, Entity<PersonHeadReader>, &mut Window, &mut App)>;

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

/// The person's pictures at full size, open over the page.
struct OpenPictures {
    /// The person they are of.
    person_id: String,
    sheet: PresentationId,
    _failures: Subscription,
}

/// What the page keeps for the person it shows, all of which another person's page replaces.
struct ShownPerson<S: PersonPageCore, H: ImageCore> {
    person_id: String,
    /// Says to core that the person's page is open.
    _open: Box<dyn Send>,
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

impl<S: PersonPageCore, H: ImageCore> ShownPerson<S, H> {
    /// Start the reads of the page of `person_id`.
    fn open(
        services: &LibraryPageServices<S, H>,
        person_id: String,
        window: WindowId,
        cx: &mut Context<GpuiPersonPage<S, H>>,
    ) -> Self {
        let open = services.pictures.people().open_person_page(person_id.clone());
        let head = PersonHeadReader::open(services, person_id.clone(), window, cx);
        let _head_changes = cx.observe(&head, |_, _, cx| cx.notify());
        let reader = PersonPageReader::open(services, &person_id, window, cx);
        let _reader_changes = cx.observe(&reader, |page, _, cx| page.reader_changed(cx));
        let sidebar = GpuiPersonSidebar::new(services, cx.weak_entity(), reader.clone(), cx);
        let page = VirtualRows::new(OVERDRAW);
        follow_scroll(page.list(), cx, GpuiPersonPage::scrolled);
        Self {
            person_id,
            _open: open,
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

    /// The rows that fill the card: See all's, else the preview's.
    fn shown_rows(&self) -> &VirtualRows<Row> {
        self.see_all.as_ref().map_or(&self.page, |see_all| &see_all.rows)
    }

    /// The list of those rows.
    fn shown_list(&self) -> &ListState {
        self.shown_rows().list()
    }
}

/// A person's page: the header, the bio, the sections with their first rows, and beside them
/// the page's menu and the person's links. *See all* shows one section's whole list in the
/// page's place.
pub struct GpuiPersonPage<S: PersonPageCore, H: ImageCore> {
    services: LibraryPageServices<S, H>,
    place: LibraryPagePlace,
    actions: PersonPageActions,
    window: WindowId,
    columns: Option<Columns>,
    scroll: PageScroll,
    /// The ring beside the line that says bae is fetching the lists.
    lists_ring: Entity<GpuiProgressRing>,
    /// The focus of the header's round picture.
    picture_focus: FocusHandle,
    pictures: Option<OpenPictures>,
    shown: ShownPerson<S, H>,
}

impl<S: PersonPageCore, H: ImageCore> GpuiPersonPage<S, H> {
    pub fn new(
        person_id: String,
        place: LibraryPagePlace,
        services: LibraryPageServices<S, H>,
        actions: PersonPageActions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&cx.entity(), window, |page, _, window, cx| {
            page.close_pictures_of_another(window, cx)
        })
        .detach();
        cx.on_release_in(window, |page, window, cx| page.close_pictures(window, cx)).detach();
        let window = window.window_handle().window_id();
        cx.observe(&services.browse, |page, _, cx| page.follow_see_all(cx)).detach();
        cx.observe(services.pictures.strings(), |page, _, cx| page.words_changed(cx)).detach();
        cx.observe(services.pictures.theme(), |_, _, cx| cx.notify()).detach();
        let scroll = PageScroll::appeared(&services.scrolls, px(0.), true, cx);
        let shown = ShownPerson::open(&services, person_id, window, cx);
        let theme = services.pictures.theme().clone();
        let lists_ring = cx.new(|cx| GpuiProgressRing::new(theme, cx));
        let mut page = Self {
            services,
            place,
            actions,
            window,
            columns: None,
            scroll,
            lists_ring,
            picture_focus: cx.focus_handle(),
            pictures: None,
            shown,
        };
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
        self.scrolled(cx);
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
            Self::follow_rows,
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
        self.report_visible(&kind, positions, cx);
    }

    /// Tell the list of `kind` the positions the view shows, and the top row if it is one of
    /// that section's.
    fn report_visible(
        &self,
        kind: &BridgePersonSectionKind,
        positions: std::ops::Range<usize>,
        cx: &mut App,
    ) {
        let index = self.list_index(kind).expect("a section whose rows show has its list");
        let list = &self.shown.lists[index].1;
        // Set when core moved the top row past the rows that the preview lays out of the section.
        // The row has then left the page, and core moves the list's window with a row that it
        // keeps.
        let left = self.preview_section(kind, cx).is_some_and(|section| {
            let end = self.positions_laid_out(section, cx);
            list.anchor_position(cx).is_some_and(|(position, _)| position >= end)
        });
        let top = self.top_section().filter(|(top, _)| !left && top == kind);
        let anchor = top.and_then(|(_, first)| {
            let row = top_anchor(self.shown.shown_list(), first)?;
            Some(ListAnchor { position: row.position * self.positions_per_row(kind), ..row })
        });
        list.set_visible(positions, anchor, cx);
    }

    /// The section `kind` as the preview shows it, none while *See all* shows a whole list.
    fn preview_section<'a>(
        &self,
        kind: &BridgePersonSectionKind,
        cx: &'a App,
    ) -> Option<&'a BridgeListedSection> {
        if self.shown.see_all.is_some() {
            return None;
        }
        self.shown.reader.read(cx).sections()?.iter().find(|section| section.kind == *kind)
    }

    /// How many positions the preview lays out of `section`: what its list says
    /// ([`PersonSectionList::laid_out`]), or, while it has no list, what the sections do.
    pub(crate) fn positions_laid_out(&self, section: &BridgeListedSection, cx: &App) -> usize {
        let list = self.list_index(&section.kind).map(|index| &self.shown.lists[index].1);
        list.map_or(section.shown as usize, |list| list.laid_out(section, cx))
    }

    /// The section whose row is on top of the list that shows, and the item of its first row.
    /// None while a heading, the bio or the header is on top.
    fn top_section(&self) -> Option<(BridgePersonSectionKind, usize)> {
        let shown = self.shown.shown_rows();
        let top = shown.list().logical_scroll_top().item_ix;
        match shown.rows().get(top)? {
            Row::Item { kind, index } => Some((kind.clone(), top - index)),
            _ => None,
        }
    }

    /// Give the list that shows its rows as the reads have them.
    fn lay_out_rows(&mut self, cx: &mut Context<Self>) {
        let whole = self.shown.see_all.is_some().then(|| self.see_all_rows(cx));
        if let Some((see_all, rows)) = self.shown.see_all.as_mut().zip(whole) {
            see_all.rows.lay_out(rows);
        } else if self.shown.head.read(cx).value().is_some() {
            let rows = self.preview_rows(cx);
            self.shown.page.lay_out(rows);
        }
    }

    /// A list or the sections changed: lay the rows out, and keep the top row where it was when
    /// core moved it.
    fn follow_rows(&mut self, cx: &mut Context<Self>) {
        let top = self.top_section();
        self.lay_out_rows(cx);
        if let Some((kind, _)) = top {
            self.keep_top_row(&kind, cx);
        }
        cx.notify();
    }

    /// Scroll to the row of the section `kind` that was on top, if core moved it to a row the
    /// page still shows.
    fn keep_top_row(&mut self, kind: &BridgePersonSectionKind, cx: &mut Context<Self>) {
        let Some(index) = self.list_index(kind) else { return };
        let Some((position, offset)) = self.shown.lists[index].1.anchor_position(cx) else {
            return;
        };
        let moved_to = position / self.positions_per_row(kind);
        let shown = self.shown.shown_rows();
        let item = shown.rows().iter().position(
            |row| matches!(row, Row::Item { kind: other, index } if other == kind && *index == moved_to),
        );
        let Some(item) = item else { return };
        keep_anchor(shown.list(), item - moved_to, (moved_to, offset));
        self.scrolled(cx);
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
        self.show_lists_share(cx);
        self.follow_rows(cx);
    }

    /// Fill the ring as far as the listing says the lists are fetched, or turn it while the
    /// listing says no share.
    fn show_lists_share(&mut self, cx: &mut Context<Self>) {
        let listing = self.shown.reader.read(cx).listing();
        let Some(BridgeListsNotice::Fetching { share }) =
            listing.and_then(|listing| listing.notice)
        else {
            return;
        };
        let share = share.map_or(RingShare::Turning, RingShare::Fixed);
        self.lists_ring.update(cx, |ring, cx| ring.show(share, cx));
    }

    /// A list's read failed after its rows arrived.
    fn list_failed(&mut self, error: &BridgeError, cx: &mut Context<Self>) {
        self.services.pictures.show_error(self.window, error, cx);
    }

    pub(crate) fn open_see_all(&self, kind: BridgePersonSectionKind, cx: &mut App) {
        let see_all = PersonSeeAll { person_id: self.shown.person_id.clone(), section: kind };
        self.services.browse.update(cx, |browse, cx| browse.open_see_all(see_all, cx));
    }

    /// The id of the person the page shows, which after a merge is the survivor's. None once the
    /// library no longer holds them, which the window's alert says.
    fn held_person_id(&self, cx: &mut App) -> Option<String> {
        let person_id = self.shown.head.read(cx).value().map(|value| value.person_id.clone());
        if person_id.is_none() {
            self.services.person_disappeared(self.window, cx);
        }
        person_id
    }

    /// *Edit…* over the person the library still holds.
    pub(crate) fn edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(person_id) = self.held_person_id(cx) else {
            return;
        };
        let head = self.shown.head.clone();
        GpuiLibraryPersonEdit::present(self.services.clone(), person_id, head, window, cx);
    }

    /// *Merge…* over the person the library still holds.
    pub(crate) fn merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(person_id) = self.held_person_id(cx) else {
            return;
        };
        (self.actions.merge)(person_id, self.shown.head.clone(), window, cx);
    }

    /// Open the pictures of the person `person_id`, named `name`, at full size over the window.
    fn open_pictures(
        &mut self,
        person_id: String,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_pictures(window, cx);
        let pictures = &self.services.pictures;
        let lightbox = cx.new(|cx| {
            PersonLightbox::new(
                person_id.clone(),
                name,
                pictures.people(),
                pictures.unanswered(),
                pictures.cancel_failed(),
                cx,
            )
        });
        let _failures = cx.subscribe_in(&lightbox, window, |page, _, failed, window, cx| {
            let ReadFailed(error) = failed;
            page.close_pictures(window, cx);
            page.services.pictures.show_error(page.window, error, cx);
        });
        let page = cx.weak_entity();
        let dismiss: WindowAction = Rc::new(move |window, cx| {
            // A released page has closed its pictures.
            page.update_unless_released(cx, |page, cx| page.close_pictures(window, cx));
        });
        let (stack, parts) = (self.services.stack.clone(), self.services.lightbox_parts());
        let sheet = GpuiPersonLightbox::open(&stack, parts, lightbox, dismiss, window, cx);
        self.pictures = Some(OpenPictures { person_id, sheet, _failures });
    }

    fn close_pictures(&mut self, window: &mut Window, cx: &mut App) {
        let Some(pictures) = self.pictures.take() else { return };
        self.services.stack.update(cx, |stack, cx| stack.withdraw(pictures.sheet, window, cx));
    }

    /// Close the pictures once the page shows another person, or none.
    fn close_pictures_of_another(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pictures) = &self.pictures else { return };
        let head = self.shown.head.read(cx).value();
        if head.is_none_or(|head| head.person_id != pictures.person_id) {
            self.close_pictures(window, cx);
        }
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
                        page.update_unless_released(cx, |page, cx| page.measured(columns, cx));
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
            let laid_out = self.positions_laid_out(section, cx);
            let positions = VisiblePositions::new(laid_out, move |data, cx| {
                let (kind, positions) = (reported.clone(), data.positions);
                // A released page has no list to read.
                page.update_unless_released(cx, |page, cx| {
                    page.section_visible(kind, positions, cx)
                });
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
        let count = self.shown.lists[index].1.stack_position_count(cx);
        let read = kind.clone();
        let positions = VisiblePositions::new(count, move |data, cx| {
            // A released page, or one that left the whole list, has nothing to read.
            page.update_unless_released(cx, |page, cx| {
                if page.list_index(&read).is_some() {
                    page.report_visible(&read, data.positions, cx);
                }
            });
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
                let (index, kind) = headings[current].clone();
                let row_drawn = index >= top;
                let width = bounds.size.width;
                let mut element = page.update(cx, |page, cx| {
                    page.held_heading(&kind, row_drawn, y - bounds.top() + height, width, cx)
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
                let left = direction.left_from_trailing(bounds, GpuiLibraryPage::INSET, SIDEBAR);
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

impl<S: PersonPageCore, H: ImageCore> Render for GpuiPersonPage<S, H> {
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
        self.lay_out_rows(cx);
        let card = if let Some(see_all) = &self.shown.see_all {
            let state = see_all.rows.list().clone();
            let reporter = self.see_all_reporter(cx);
            card.child(self.list_element(&state, Rc::new(vec![reporter]), cx))
        } else if self.shown.head.read(cx).value().is_some() {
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
