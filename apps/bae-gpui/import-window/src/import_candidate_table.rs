//! The import list's table: one row for each position of core's flat list, headers included, in
//! a virtual list. A position whose row has not arrived shows its place. The header of the group
//! on top is pinned over the rows.
//!
//! A release's row is a view of its own, so a delivery renders the rows it changed. The list
//! measures rows past its edges, so each row is drawn only once the list lays it out on screen:
//! measuring a position takes its height alone.

use std::{collections::HashMap, ops::Range};

use bae_gpui_bae_kit::{BridgeImportListItem, BridgeImportListRequest};
use bae_gpui_bae_kit_services::{ImageCore, ImportKeys};
use bae_gpui_bae_kit_views::{resize_run, view_work_counter::ViewWorkCounter, VisiblePositions};
use bae_gpui_services::import_list_slot::{
    ImportListPlace, ImportListScroll, ImportListSlot, ImportRows,
};
use gpui::{
    canvas, div, list, point, px, size, AnyElement, AnyView, App, AppContext, AvailableSpace,
    Bounds, ContentMask, Context, ElementId, Entity, InteractiveElement, IntoElement,
    ListAlignment, ListOffset, ListState, ParentElement, Pixels, Render, Role,
    StatefulInteractiveElement, StyleRefinement, Styled, Task, Window,
};

use crate::{
    GpuiImportGroupHeader, GpuiImportRow, ImportCandidateTableLayout, ImportListEntryActions,
    ImportListPinnedHeader, ImportListRowEnvironment, InvalidCandidateRow,
};

/// How far past its edges the list measures rows, which is what a scroll upward can move
/// through at once.
const OVERDRAW: Pixels = px(200.);

/// What the table last told the list's slot.
#[derive(PartialEq)]
struct Report {
    /// The list on screen as it was told.
    request: Option<BridgeImportListRequest>,
    rows: Range<usize>,
    place: ImportListPlace,
}

pub struct ImportCandidateTable<H> {
    environment: ImportListRowEnvironment<H>,
    actions: ImportListEntryActions,
    slot: Entity<ImportListSlot>,
    rows: Entity<ImportRows>,
    /// The keys of the selected candidates.
    selected: ImportKeys,
    list: ListState,
    /// The view of each release's row the table has drawn, by the row's key, while the list's
    /// window holds it.
    views: HashMap<String, Entity<GpuiImportRow<H>>>,
    reported: Option<Report>,
    /// Whether the person has scrolled since the table last reported, so that the slot's place
    /// is behind the list.
    scrolled: bool,
    /// The read of where the release of the person's place sits, after rows moved under it.
    /// Until it answers, the table reports that place and not the row now on top.
    keeping: Option<Task<()>>,
}

impl<H: ImageCore> ImportCandidateTable<H> {
    /// The table of the list that `slot` reads into `rows`, at the place the person left it.
    pub fn new(
        environment: ImportListRowEnvironment<H>,
        actions: ImportListEntryActions,
        slot: Entity<ImportListSlot>,
        rows: Entity<ImportRows>,
        selected: ImportKeys,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&slot, |table, _, cx| table.follow_slot(cx)).detach();
        cx.observe(&rows, |table, _, cx| table.follow_rows(cx)).detach();
        cx.subscribe(&slot, |table, _, scroll: &ImportListScroll, cx| {
            table.follow_scroll(scroll, cx)
        })
        .detach();
        cx.observe(&environment.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&environment.strings, |_, _, cx| cx.notify()).detach();
        let list = ListState::new(rows.read(cx).position_count(), ListAlignment::Top, OVERDRAW);
        // The list calls its handler for the person's scrolls alone.
        let scrolled = cx.weak_entity();
        list.set_scroll_handler(move |_, _, cx| {
            drop(scrolled.update(cx, |table, cx| table.scrolled(cx)));
        });
        let place = slot.read(cx).place().clone();
        let mut table = Self {
            environment,
            actions,
            slot,
            rows,
            selected,
            list,
            views: HashMap::new(),
            reported: None,
            scrolled: false,
            keeping: None,
        };
        // Rows that came or went above the top one while no table showed moved it.
        table.open_at(&place, cx);
        table
    }

    /// Show the candidates at `selected` as the selected ones.
    pub fn show_selected(&mut self, selected: ImportKeys, cx: &mut Context<Self>) {
        if self.selected != selected {
            self.selected = selected;
            self.refresh_views(cx);
            cx.notify();
        }
    }

    /// Report to the slot again once another list is on screen.
    fn follow_slot(&mut self, cx: &mut Context<Self>) {
        let shown = self.slot.read(cx).request();
        if self.reported.as_ref().is_some_and(|report| report.request.as_ref() != shown) {
            cx.notify();
        }
    }

    fn follow_scroll(&mut self, scroll: &ImportListScroll, cx: &mut Context<Self>) {
        match scroll {
            ImportListScroll::Opening(place) => self.open_at(place, cx),
            ImportListScroll::Reveal(position) => {
                self.keeping = None;
                self.count_items(cx);
                self.centre(*position, cx);
            }
        }
        cx.notify();
    }

    /// Put `place` on top, and then its release where core says it sits.
    fn open_at(&mut self, place: &ImportListPlace, cx: &mut Context<Self>) {
        self.keeping = None;
        self.count_items(cx);
        self.list.scroll_to(ListOffset { item_ix: place.position, offset_in_item: place.offset });
        self.keep_place(cx);
    }

    /// Scroll the row at `position` to the middle of the view, or as near as the list's top
    /// lets it.
    fn centre(&mut self, position: usize, cx: &App) {
        let view = self.list.viewport_bounds().size.height;
        let room = ((view - self.height(position, cx)) / 2.).max(px(0.));
        let (mut top, mut above) = (position, px(0.));
        while above < room && top > 0 {
            top -= 1;
            above += self.height(top, cx);
        }
        let offset = (above - room).max(px(0.));
        self.list.scroll_to(ListOffset { item_ix: top, offset_in_item: offset });
    }

    /// Take the rows the list holds now, keeping the release on top where it is.
    fn follow_rows(&mut self, cx: &mut Context<Self>) {
        self.count_items(cx);
        // A list the person has scrolled since the last report stays where they put it.
        if !self.scrolled {
            self.keep_place(cx);
        }
        self.refresh_views(cx);
        cx.notify();
    }

    /// Ask where the release of the person's place sits now, and put it back there.
    fn keep_place(&mut self, cx: &mut Context<Self>) {
        let Some(located) = self.slot.update(cx, ImportListSlot::position_of_place) else {
            return;
        };
        let offset = self.slot.read(cx).place().offset;
        self.keeping = Some(cx.spawn(async move |table, cx| {
            let position = located.await;
            drop(table.update(cx, |table, cx| {
                table.keeping = None;
                match position {
                    Some(position) if position == table.list.logical_scroll_top().item_ix => {}
                    Some(position) => {
                        table
                            .list
                            .scroll_to(ListOffset { item_ix: position, offset_in_item: offset });
                        cx.notify();
                    }
                    // The list no longer shows the release, so the row on top is the place.
                    None => cx.notify(),
                }
            }));
        }));
    }

    /// The person scrolled: the list stays where they put it, and no reveal moves it.
    fn scrolled(&mut self, cx: &mut Context<Self>) {
        self.scrolled = true;
        self.keeping = None;
        self.slot.update(cx, ImportListSlot::cancel_reveal);
    }

    /// Give the list one item for each position. Rows come and go at its end, so that the list
    /// keeps the position on top.
    fn count_items(&mut self, cx: &App) {
        let count = self.rows.read(cx).position_count();
        resize_run(&self.list, 0..self.list.item_count(), count);
    }

    /// Show each drawn row as the window delivers it now, and drop those it no longer holds.
    fn refresh_views(&mut self, cx: &mut Context<Self>) {
        let mut views = std::mem::take(&mut self.views);
        let kept: Vec<_> =
            self.rows
                .read(cx)
                .delivered()
                .iter()
                .filter_map(|item| match item {
                    BridgeImportListItem::Candidate { stable_key, row, group } => {
                        let view = views.remove(stable_key)?;
                        Some((stable_key.clone(), view, row.clone(), group.is_some()))
                    }
                    BridgeImportListItem::GroupHeader { .. }
                    | BridgeImportListItem::Invalid { .. } => None,
                })
                .collect();
        for (key, view, row, grouped) in kept {
            let selected = self.selected.contains(&row.candidate_key);
            view.update(cx, |view, cx| view.show(row, grouped, selected, cx));
            self.views.insert(key, view);
        }
    }

    /// Tell the slot the rows on screen and the place, when either changed.
    fn report(&mut self, visible: Range<usize>, cx: &mut Context<Self>) {
        self.scrolled = false;
        let top = self.list.logical_scroll_top();
        let candidate_key = match self.rows.read(cx).row(top.item_ix) {
            Some(BridgeImportListItem::Candidate { row, .. }) => Some(row.candidate_key.clone()),
            Some(
                BridgeImportListItem::GroupHeader { .. } | BridgeImportListItem::Invalid { .. },
            )
            | None => None,
        };
        let slot = self.slot.read(cx);
        let place = match self.keeping {
            Some(_) => slot.place().clone(),
            None => {
                ImportListPlace { candidate_key, position: top.item_ix, offset: top.offset_in_item }
            }
        };
        let report =
            Report { request: slot.request().cloned(), rows: top.item_ix..visible.end, place };
        if self.reported.as_ref() == Some(&report) {
            return;
        }
        let (rows, place) = (report.rows.clone(), report.place.clone());
        self.slot.update(cx, |slot, cx| slot.report_viewport(rows, place, cx));
        self.reported = Some(report);
    }

    fn height(&self, position: usize, cx: &App) -> Pixels {
        match self.rows.read(cx).row(position) {
            Some(BridgeImportListItem::GroupHeader { .. }) => {
                ImportCandidateTableLayout::header_row_height()
            }
            Some(BridgeImportListItem::Candidate { row, .. }) => {
                ImportCandidateTableLayout::height_for_row(row)
            }
            Some(BridgeImportListItem::Invalid { invalid_candidate, .. }) => {
                ImportCandidateTableLayout::height_for_invalid(invalid_candidate)
            }
            None => ImportCandidateTableLayout::row_height(),
        }
    }

    /// The row at `position`, or its place while it has not arrived.
    fn row(&mut self, position: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.rows.read(cx).row(position).cloned() else {
            return div().size_full().into_any_element();
        };
        match item {
            BridgeImportListItem::GroupHeader { header } => GpuiImportGroupHeader {
                id: ElementId::Name(header.stable_key.into()),
                group: header.group,
                expanded: header.expanded,
            }
            .element(&self.environment, &self.actions, window, cx),
            BridgeImportListItem::Candidate { stable_key, row, group } => {
                let selected = self.selected.contains(&row.candidate_key);
                let (environment, actions) = (&self.environment, &self.actions);
                let view = self.views.entry(stable_key).or_insert_with(|| {
                    let (environment, actions) = (environment.clone(), actions.clone());
                    cx.new(|cx| {
                        GpuiImportRow::new(environment, actions, row, group.is_some(), selected, cx)
                    })
                });
                AnyView::from(view.clone())
                    .cached(StyleRefinement::default().size_full())
                    .into_any_element()
            }
            BridgeImportListItem::Invalid { stable_key, invalid_candidate } => {
                let selected = self.selected.contains(&invalid_candidate.candidate_key);
                InvalidCandidateRow {
                    id: ElementId::Name(stable_key.into()),
                    invalid: invalid_candidate,
                    selected,
                }
                .element(&self.environment, &self.actions, window, cx)
            }
        }
    }

    /// Lay the pinned header out over the top of the list, `bounds`, and answer it with the
    /// strip that cuts it off.
    fn pinned_header(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(AnyElement, Bounds<Pixels>)> {
        let top = self.list.logical_scroll_top();
        let item = self.rows.read(cx).row(top.item_ix);
        let on_top = matches!(item, Some(BridgeImportListItem::GroupHeader { .. }));
        let pinned = ImportListPinnedHeader::over(item)?;
        let height = ImportCandidateTableLayout::header_row_height();
        // The header leaves with the last row of its group.
        let lift = if pinned.ends { top.offset_in_item } else { px(0.) };
        if lift >= height {
            return None;
        }
        let header = GpuiImportGroupHeader {
            id: ElementId::Name(pinned.header.stable_key.into()),
            group: pinned.header.group,
            expanded: pinned.header.expanded,
        };
        // A screen reader hears the header's own row while that row is on top, and the pinned
        // header once the row has left the list's view.
        let header = if on_top {
            header.drawn_over_row(&self.environment, &self.actions, window, cx)
        } else {
            header.element(&self.environment, &self.actions, window, cx)
        };
        let mut element = div()
            .w_full()
            .tab_group()
            .tab_index(0)
            .block_mouse_except_scroll()
            .child(header)
            .into_any_element();
        let strip = Bounds::new(bounds.origin, size(bounds.size.width, height));
        window.with_content_mask(Some(ContentMask { bounds: strip }), |window| {
            let space =
                size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::MinContent);
            element.prepaint_as_root(
                point(bounds.origin.x, bounds.origin.y - lift),
                space,
                window,
                cx,
            );
        });
        Some((element, strip))
    }
}

impl<H: ImageCore> Render for ImportCandidateTable<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let surface = self.environment.theme.read(cx).theme().surfaces().surface;
        let table = cx.entity();
        let reported = table.clone();
        let positions = VisiblePositions::new(self.list.item_count(), move |visible, cx| {
            reported.update(cx, |table, cx| table.report(visible.positions, cx));
        });
        let drawn = table.clone();
        let rows = list(self.list.clone(), move |position, _, cx| {
            let height = drawn.read(cx).height(position, cx);
            let (table, positions) = (drawn.clone(), positions.clone());
            canvas(
                move |bounds, window, cx| {
                    let content = table.update(cx, |table, cx| table.row(position, window, cx));
                    let mut row = div()
                        .relative()
                        .size_full()
                        .child(content)
                        .child(positions.marker(position..position + 1))
                        .into_any_element();
                    let space = bounds.size.map(AvailableSpace::Definite);
                    row.prepaint_as_root(bounds.origin, space, window, cx);
                    row
                },
                |_, mut row, window, cx| row.paint(window, cx),
            )
            .w_full()
            .h(height)
            .into_any_element()
        });
        let pinned = canvas(
            move |bounds, window, cx| {
                table.update(cx, |table, cx| table.pinned_header(bounds, window, cx))
            },
            |_, pinned: Option<(AnyElement, Bounds<Pixels>)>, window, cx| {
                if let Some((mut header, strip)) = pinned {
                    window.with_content_mask(Some(ContentMask { bounds: strip }), |window| {
                        header.paint(window, cx)
                    });
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        div()
            .id("import-list")
            .role(Role::List)
            .tab_group()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(surface)
            // Tab reaches the pinned header before the rows under it.
            .child(div().size_full().tab_group().tab_index(1).child(rows.size_full()))
            .child(pinned)
    }
}
