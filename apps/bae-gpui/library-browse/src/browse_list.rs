use std::{cell::RefCell, ops::Range, rc::Rc};

use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_bae_kit_services::ListAnchor;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_library_kit::{GpuiLibraryRow, PersonList};
use bae_gpui_page_heading::{LibraryPageScrolls, PageScroll};
use bae_gpui_services::kept_scroll::KeptScroll;
use gpui::{
    canvas, div, point, px, uniform_list, AnyElement, App, Bounds, Context, Empty, Entity,
    InteractiveElement, IntoElement, ParentElement, Pixels, Point, Render, ScrollEvent, Styled,
    UniformListDecoration, UniformListScrollHandle, Window,
};

use crate::BrowseSummaryDisplay;

/// Builds the row at a position of the list.
pub(crate) type RowBuilder = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// The artists or composers list: a row for each position of the list's query, of which it
/// builds the ones in view and reports them to the query.
pub(crate) struct BrowseList<Row: 'static> {
    list: Entity<PersonList<Row>>,
    row: RowBuilder,
    /// The offset the list keeps while it is out of view.
    kept: Rc<RefCell<KeptScroll<String>>>,
    scroll: UniformListScrollHandle,
    /// The list's scroll on the Library's page, which the heading follows.
    page: PageScroll,
}

impl<Row: BrowseSummaryDisplay> BrowseList<Row> {
    pub(crate) fn new(
        list: Entity<PersonList<Row>>,
        kept: Rc<RefCell<KeptScroll<String>>>,
        row: RowBuilder,
        scrolls: &Entity<LibraryPageScrolls>,
        cx: &mut Context<Self>,
    ) -> Self {
        let scroll = UniformListScrollHandle::new();
        let top = kept.borrow().offset;
        set_top(&scroll, top);
        let page = PageScroll::appeared(scrolls, top, true, cx);
        cx.observe(&list, |view, _, cx| {
            view.follow_list(cx);
            cx.notify();
        })
        .detach();
        let mut view = Self { list, row, kept, scroll, page };
        // The list's query went on reading while the list was out of view.
        view.follow_list(cx);
        view
    }

    /// Move the scroll with the list: with the top row when rows came or went above it, and to
    /// the top when nobody is left.
    fn follow_list(&mut self, cx: &mut Context<Self>) {
        let list = self.list.read(cx);
        if let Some((position, offset)) = list.anchor_position() {
            keep_row(&self.scroll, position, offset);
        }
        if list.count().is_some() && list.position_count() == 0 {
            set_top(&self.scroll, px(0.));
            self.stand_at(px(0.), cx);
        }
    }

    /// The offset the scroll stands at. A wheel turn can take the handle's offset past either
    /// end until the list lays out again.
    fn top(&self) -> Pixels {
        let handle = &self.scroll.0.borrow().base_handle;
        (-handle.offset().y).clamp(px(0.), handle.max_offset().y)
    }

    /// Keep `top` as the offset the scroll stands at, and move the heading with it when it
    /// changed.
    fn stand_at(&mut self, top: Pixels, cx: &mut Context<Self>) {
        if self.kept.borrow().offset == top {
            return;
        }
        self.kept.borrow_mut().offset = top;
        self.page.moved(top, cx);
    }

    fn scrolled(&mut self, _: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.stand_at(self.top(), cx);
    }

    /// Before the query has answered, report the rows that a view of `height` covers at the
    /// kept offset, and one more.
    fn report_unanswered(&mut self, height: Pixels, cx: &mut Context<Self>) {
        let first = (self.kept.borrow().offset / GpuiLibraryRow::height()).floor() as usize;
        let rows = rows_covering(height);
        self.list.update(cx, |list, _| list.set_visible(first..first + rows, None));
    }

    /// The list laid the rows of `visible` out in view, its scroll at `top`.
    fn laid_out(
        &mut self,
        visible: Range<usize>,
        top: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.list.update(cx, |list, _| {
            let anchor = list.row(visible.start).map(|row| ListAnchor {
                id: row.person_id().to_owned(),
                position: visible.start,
                offset: GpuiLibraryRow::height() * visible.start as f32 - top,
            });
            list.set_visible(visible, anchor);
        });
        // Fewer rows can move the scroll as the list lays out, where the heading hears of no
        // change until the draw is done.
        if self.kept.borrow().offset != top {
            cx.defer_in(window, move |list, _, cx| list.stand_at(top, cx));
        }
    }
}

/// The rows a view of `height` covers, and one more.
pub(crate) fn rows_covering(height: Pixels) -> usize {
    (height / GpuiLibraryRow::height()).ceil() as usize + 1
}

/// Scroll so that the row at `position` stands `offset` below the top of the view.
pub(crate) fn keep_row(scroll: &UniformListScrollHandle, position: usize, offset: Pixels) {
    set_top(scroll, GpuiLibraryRow::height() * position as f32 - offset);
}

fn set_top(scroll: &UniformListScrollHandle, top: Pixels) {
    scroll.0.borrow().base_handle.set_offset(point(px(0.), -top));
}

/// Tells the list which rows its layout has in view.
struct LaidOut<Row: 'static>(Entity<BrowseList<Row>>);

impl<Row: BrowseSummaryDisplay> UniformListDecoration for LaidOut<Row> {
    fn compute(
        &self,
        visible_range: Range<usize>,
        _: Bounds<Pixels>,
        scroll_offset: Point<Pixels>,
        _: Pixels,
        _: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.0.update(cx, |list, cx| list.laid_out(visible_range, -scroll_offset.y, window, cx));
        Empty.into_any_element()
    }
}

/// The row at `position`, built only when it is prepainted. The list lays one row out to
/// measure it and never prepaints that one, so measuring a row asks for no picture.
fn built_on_prepaint(position: usize, row: RowBuilder) -> AnyElement {
    canvas(
        move |bounds, window, cx| {
            let mut built =
                div().w(bounds.size.width).child(row(position, window, cx)).into_any_element();
            built.layout_as_root(bounds.size.into(), window, cx);
            built.prepaint_at(bounds.origin, window, cx);
            built
        },
        |_, mut built, window, cx| built.paint(window, cx),
    )
    .w_full()
    .h(GpuiLibraryRow::height())
    .into_any_element()
}

impl<Row: BrowseSummaryDisplay> BrowseList<Row> {
    /// The list's rows, or before the query has counted them nothing but the report of the
    /// rows that will be in view.
    fn rows(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.list.read(cx).position_count();
        if count == 0 {
            let view = cx.entity();
            return canvas(
                move |bounds, _, cx| {
                    view.update(cx, |list, cx| list.report_unanswered(bounds.size.height, cx));
                },
                |_, _, _, _| {},
            )
            .size_full()
            .into_any_element();
        }
        let row = self.row.clone();
        uniform_list("browse-list", count, move |positions, _, _| {
            positions.map(|position| built_on_prepaint(position, row.clone())).collect()
        })
        .track_scroll(&self.scroll)
        .with_decoration(LaidOut(cx.entity()))
        .size_full()
        .px(ThemeSpace::RELATED)
        .pt(ThemeSpace::INLINE)
        .into_any_element()
    }
}

impl<Row: BrowseSummaryDisplay> Render for BrowseList<Row> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        // The list ends where the card beside it does. A uniform list builds no row in its own
        // bottom padding, so the column keeps that room. The list's own scroll listener runs
        // first, so this one hears the moved offset.
        div()
            .size_full()
            .pb(ThemeSpace::SECTION)
            .on_scroll(cx.listener(Self::scrolled))
            .child(self.rows(cx))
    }
}
