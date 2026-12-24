//! The import list's table: one row for each position of core's flat list, headers included, in
//! a virtual list. A position whose row has not arrived shows its place. The header of the group
//! on top is pinned over the rows.
//!
//! A release's row is a view of its own, so a delivery renders the rows it changed. The list
//! measures rows past its edges, so each row is drawn only once the list lays it out on screen:
//! measuring a position takes its height alone.
//!
//! The table says what the person picks with a press, an arrow key or Select All, and whoever
//! shows it edits the selection.

use std::{collections::HashMap, ops::Range};

use bae_gpui_bae_kit::{BridgeImportListItem, BridgeImportListRequest};
use bae_gpui_bae_kit_services::{ImageCore, ImportKeys};
use bae_gpui_bae_kit_views::{resize_run, view_work_counter::ViewWorkCounter, VisiblePositions};
use bae_gpui_form_fields::edit_actions;
use bae_gpui_services::{
    import_list_slot::{
        ImportListPlace, ImportListRelease, ImportListScroll, ImportListSlot, ImportRows,
    },
    import_selection::SelectionGesture,
};
use gpui::{
    canvas, div, list, point, px, size, AnyElement, AnyView, App, AppContext, AvailableSpace,
    Bounds, ContentMask, Context, ElementId, Entity, EventEmitter, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ListAlignment, ListOffset, ListState, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Render, Role, StatefulInteractiveElement, StyleRefinement, Styled, Task,
    Window,
};

use crate::{
    imported_release, GpuiImportGroupHeader, GpuiImportRow, ImportCandidateTableLayout,
    ImportListEntryActions, ImportListPinnedHeader, ImportListRowEnvironment, InvalidCandidateRow,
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

/// What the person picks in the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportListGesture {
    /// The release at `key`, by a press or an arrow key.
    Pick { key: Vec<u8>, gesture: SelectionGesture },
    /// Every release the list shows.
    SelectAll,
}

/// The release the person is on, which the arrow keys move from.
struct Cursor {
    key: Vec<u8>,
    /// Where its row was drawn in the frame on screen; none when that frame drew it nowhere.
    drawn_at: Option<usize>,
}

/// The key a row is selected by; a header has none.
fn selection_key(row: &BridgeImportListItem) -> Option<&[u8]> {
    match row {
        BridgeImportListItem::Candidate { row, .. } => Some(&row.candidate_key),
        BridgeImportListItem::Invalid { invalid_candidate, .. } => {
            Some(&invalid_candidate.candidate_key)
        }
        BridgeImportListItem::GroupHeader { .. } => None,
    }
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
    /// What has the keys while the person is on a release's row, by the release's key, for the
    /// releases the list's window holds and the one the person is on.
    row_focus: HashMap<Vec<u8>, FocusHandle>,
    reported: Option<Report>,
    /// Whether the person has scrolled since the table last reported, so that the slot's place
    /// is behind the list.
    scrolled: bool,
    /// The read of where the release of the person's place sits, after rows moved under it.
    /// Until it answers, the table reports that place and not the row now on top.
    keeping: Option<Task<()>>,
    cursor: Option<Cursor>,
    /// The position on top in the frame being drawn.
    drawing_top: usize,
    /// The read of where the arrow key pressed last goes.
    stepping: Option<Task<()>>,
    /// What has the keys while no row on screen does.
    focus: FocusHandle,
}

impl<H: ImageCore> EventEmitter<ImportListGesture> for ImportCandidateTable<H> {}

impl<H: ImageCore> ImportCandidateTable<H> {
    /// The table of the list that `slot` reads into `rows`, at the place the person left it.
    pub fn new(
        environment: ImportListRowEnvironment<H>,
        actions: ImportListEntryActions,
        slot: Entity<ImportListSlot>,
        rows: Entity<ImportRows>,
        selected: ImportKeys,
        window: &mut Window,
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
        // The row that has the keys can stop being drawn, as when it scrolls away or leaves the
        // list. The table then takes the keys from it.
        cx.on_focus_lost(window, |table, window, cx| {
            let from_table = window
                .focus_lost_restore_target(cx)
                .is_some_and(|under| table.focus.contains(&under, window));
            if from_table {
                window.focus(&table.focus, cx);
            }
        })
        .detach();
        let place = slot.read(cx).place().clone();
        let mut table = Self {
            environment,
            actions,
            slot,
            rows,
            selected,
            list,
            views: HashMap::new(),
            row_focus: HashMap::new(),
            reported: None,
            scrolled: false,
            keeping: None,
            cursor: None,
            drawing_top: 0,
            stepping: None,
            focus: cx.focus_handle(),
        };
        // Rows that came or went above the top one while no table showed moved it.
        table.open_at(&place, cx);
        table
    }

    /// Show the candidates at `selected` as the selected ones.
    pub fn show_selected(&mut self, selected: ImportKeys, cx: &mut Context<Self>) {
        if self.selected != selected {
            // The arrows no longer move from a release that left the selection.
            self.cursor = self.cursor.take().filter(|cursor| selected.contains(&cursor.key));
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
                self.stepping = None;
                self.count_items(cx);
                self.centre(*position, cx);
            }
        }
        cx.notify();
    }

    /// Put `place` on top, and then its release where core says it sits.
    fn open_at(&mut self, place: &ImportListPlace, cx: &mut Context<Self>) {
        self.keeping = None;
        self.stepping = None;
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

    /// Ask where the release of the person's place sits now, and put it back there. The count
    /// and the rows are read apart, so the answer can be ahead of the rows the table has; the
    /// place then stays kept until the delivery of those rows asks again.
    fn keep_place(&mut self, cx: &mut Context<Self>) {
        let Some(located) = self.slot.update(cx, ImportListSlot::position_of_place) else {
            return;
        };
        let place = self.slot.read(cx).place().clone();
        self.keeping = Some(cx.spawn(async move |table, cx| {
            let position = located.await;
            drop(table.update(cx, |table, cx| {
                let ahead_of_rows = position
                    .and_then(|position| table.rows.read(cx).row(position))
                    .is_some_and(|row| selection_key(row) != place.candidate_key.as_deref());
                if ahead_of_rows {
                    return;
                }
                table.keeping = None;
                match position {
                    Some(position) if position == table.list.logical_scroll_top().item_ix => {}
                    Some(position) => {
                        table.list.scroll_to(ListOffset {
                            item_ix: position,
                            offset_in_item: place.offset,
                        });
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
        self.stepping = None;
        self.slot.update(cx, ImportListSlot::cancel_reveal);
    }

    /// Give the list one item for each position. Rows come and go at its end, so that the list
    /// keeps the position on top.
    fn count_items(&mut self, cx: &App) {
        let count = self.rows.read(cx).position_count();
        let was_empty = self.list.item_count() == 0;
        resize_run(&self.list, 0..self.list.item_count(), count);
        // GPUI moves a top item down with rows inserted at it, and an empty list's first rows
        // show from its top.
        if was_empty {
            self.list.scroll_to(ListOffset::default());
        }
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
        let mut focus = std::mem::take(&mut self.row_focus);
        let cursor = self.cursor.as_ref().map(|cursor| cursor.key.as_slice());
        let held = self.rows.read(cx).delivered().iter().filter_map(selection_key);
        self.row_focus = held.chain(cursor).filter_map(|key| focus.remove_entry(key)).collect();
    }

    /// Take a press of the row at `position`. A second press of an imported release's row opens
    /// its album.
    fn press(
        &mut self,
        position: usize,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event.click_count {
            1 => {
                let Some(key) = self.rows.read(cx).row(position).and_then(selection_key) else {
                    return;
                };
                let key = key.to_vec();
                self.cursor = Some(Cursor { key: key.clone(), drawn_at: Some(position) });
                cx.emit(ImportListGesture::Pick { key, gesture: event.modifiers.into() });
            }
            2 => {
                let Some(BridgeImportListItem::Candidate { row, .. }) =
                    self.rows.read(cx).row(position)
                else {
                    return;
                };
                if let Some(release) = imported_release(row) {
                    let (release, show) = (release.clone(), self.actions.show_in_library.clone());
                    window.defer(cx, move |window, cx| show(&release, window, cx));
                }
            }
            _ => {}
        }
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        let plain = !modifiers.control && !modifiers.alt && !modifiers.platform;
        match event.keystroke.key.as_str() {
            "a" if modifiers.secondary(cx) && !modifiers.shift && !modifiers.alt => {
                cx.emit(ImportListGesture::SelectAll);
            }
            "up" if plain => self.step(false, modifiers.shift, window, cx),
            "down" if plain => self.step(true, modifiers.shift, window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Pick the release above or below the picked one, past any header, extending the selection
    /// with `extend`. With the picked row out of view, pick the first release in view.
    fn step(&mut self, down: bool, extend: bool, window: &mut Window, cx: &mut Context<Self>) {
        let top = self.list.logical_scroll_top().item_ix;
        let end = self.reported.as_ref().map_or(top, |report| report.rows.end);
        let from = self
            .cursor
            .as_ref()
            .and_then(|cursor| cursor.drawn_at)
            .filter(|at| (top..end).contains(at));
        let (start, upward) = match from {
            Some(from) if down => (from + 1, false),
            Some(from) => match from.checked_sub(1) {
                Some(above) => (above, true),
                None => return,
            },
            None => (top, false),
        };
        let Some(found) = self.slot.update(cx, |slot, cx| slot.release_from(start, upward, cx))
        else {
            return;
        };
        self.slot.update(cx, ImportListSlot::cancel_reveal);
        let gesture = if extend { SelectionGesture::Extend } else { SelectionGesture::Replace };
        self.stepping = Some(cx.spawn_in(window, async move |table, cx| {
            let Some(release) = found.await else { return };
            drop(
                table
                    .update_in(cx, |table, window, cx| table.step_to(release, gesture, window, cx)),
            );
        }));
    }

    /// Pick `release` and give its row the keys.
    fn step_to(
        &mut self,
        release: ImportListRelease,
        gesture: SelectionGesture,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ImportListRelease { candidate_key: key, position } = release;
        let focus = self.focus_of(&key, cx);
        window.focus(&focus, cx);
        self.list.scroll_to_reveal_item(position);
        self.cursor = Some(Cursor { key: key.clone(), drawn_at: None });
        cx.emit(ImportListGesture::Pick { key, gesture });
        cx.notify();
    }

    /// What has the keys while the person is on the row of the release at `key`.
    fn focus_of(&mut self, key: &[u8], cx: &mut Context<Self>) -> FocusHandle {
        self.row_focus.entry(key.to_vec()).or_insert_with(|| cx.focus_handle()).clone()
    }

    /// Note that the frame draws the release at `key` at `position`. A selected release on screen
    /// is the one the person is on when no press or arrow key put them on another.
    fn note_drawn(&mut self, key: &[u8], position: usize, selected: bool) {
        match &mut self.cursor {
            Some(cursor) if cursor.key == key => cursor.drawn_at = Some(position),
            None if selected && position >= self.drawing_top => {
                self.cursor = Some(Cursor { key: key.to_vec(), drawn_at: Some(position) });
            }
            Some(_) | None => {}
        }
    }

    /// The row at `position` as `content` draws it, taking the person's presses.
    fn pressable(
        &self,
        position: usize,
        content: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .size_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |table, event: &MouseDownEvent, window, cx| {
                    table.press(position, event, window, cx)
                }),
            )
            .child(content)
            .into_any_element()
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
                self.note_drawn(&row.candidate_key, position, selected);
                let focus = self.focus_of(&row.candidate_key, cx);
                let (environment, actions) = (&self.environment, &self.actions);
                let view = self.views.entry(stable_key).or_insert_with(|| {
                    let (environment, actions) = (environment.clone(), actions.clone());
                    let grouped = group.is_some();
                    cx.new(|cx| {
                        GpuiImportRow::new(environment, actions, row, grouped, selected, focus, cx)
                    })
                });
                let view = view.clone();
                let content = AnyView::from(view)
                    .cached(StyleRefinement::default().size_full())
                    .into_any_element();
                self.pressable(position, content, cx)
            }
            BridgeImportListItem::Invalid { stable_key, invalid_candidate } => {
                let selected = self.selected.contains(&invalid_candidate.candidate_key);
                self.note_drawn(&invalid_candidate.candidate_key, position, selected);
                let focus = self.focus_of(&invalid_candidate.candidate_key, cx);
                let id = ElementId::Name(stable_key.into());
                let content =
                    InvalidCandidateRow { id, invalid: invalid_candidate, selected, focus }
                        .element(&self.environment, &self.actions, window, cx);
                self.pressable(position, content, cx)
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
        // The rows note where they are drawn as the list lays them out.
        self.drawing_top = self.list.logical_scroll_top().item_ix;
        if let Some(cursor) = &mut self.cursor {
            cursor.drawn_at = None;
        }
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
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_action(cx.listener(|_, _: &edit_actions::SelectAll, _, cx| {
                cx.emit(ImportListGesture::SelectAll);
            }))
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
