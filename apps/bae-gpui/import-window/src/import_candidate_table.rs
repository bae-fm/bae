//! The import list's table: one row for each position of core's flat list, headers included, in
//! a virtual list. A position whose row has not arrived shows its place. The header of the group
//! on top is pinned over the rows.
//!
//! A release's row is a view of its own, so a delivery renders the rows it changed. The list
//! measures rows past its edges, so each row is drawn only once the list lays it out on screen:
//! measuring a position takes its height alone. A row's cover is asked for before that, when the
//! list's window delivers the row.
//!
//! The table says what the person picks with a press, an arrow key or Select All, and whoever
//! shows it edits the selection.

use std::{collections::HashMap, ops::Range};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeImportListItem, BridgeImportListRequest, BridgeImportedRelease,
};
use bae_gpui_bae_kit_services::{ImageCore, ImportKeys};
use bae_gpui_bae_kit_views::{
    focus::{FocusNext, FocusPrevious},
    key_read, resize_run,
    ring::{focus_color, Ringed},
    view_work_counter::ViewWorkCounter,
    ArrowPress, KeyStep, VisiblePositions,
};
use bae_gpui_form_fields::edit_actions;
use bae_gpui_services::{
    import_list_slot::{
        candidate_key, ImportListExtension, ImportListPlace, ImportListRelease, ImportListScroll,
        ImportListSlot, ImportRows,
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

/// One decode of a release row's cover at a scale, ahead of the row's drawing.
struct CoverDecode {
    cover: BridgeCoverImageSource,
    /// The window's scale, which sets the size the cover decodes at.
    scale: f32,
    _decoding: Task<()>,
}

/// What the table last told the list's slot.
#[derive(PartialEq)]
struct Report {
    /// The list on screen as it was told.
    request: Option<BridgeImportListRequest>,
    rows: Range<usize>,
    place: ImportListPlace,
}

/// A release's row as the table drew it, which a press of the row acts on.
struct DrawnRelease {
    key: Vec<u8>,
    selected: bool,
    imported: Option<BridgeImportedRelease>,
}

/// What the person picks in the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportListGesture {
    /// The release at `key`, by a press or an arrow key.
    Pick { key: Vec<u8>, gesture: SelectionGesture },
    /// `range`, the releases from the selection's anchor to the one at `key`, by an arrow key
    /// with Shift.
    Extend { key: Vec<u8>, range: ImportKeys },
    /// Every release the list shows.
    SelectAll,
}

/// What core answered the read of an arrow key.
enum KeyAnswer {
    /// The release the key picks.
    Move(ImportListRelease),
    /// What a press with Shift selects.
    Extend(ImportListExtension),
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
    /// The cover of each release's row the list's window holds, by the row's key. The table
    /// draws a row once it is on screen, and asks for these before.
    cover_decodes: HashMap<String, CoverDecode>,
    /// What has the keys while the person is on a release's row, by the release's key, for the
    /// releases the list's window holds and the one the person picked last.
    row_focus: HashMap<Vec<u8>, FocusHandle>,
    reported: Option<Report>,
    /// Whether the person has scrolled since the table last reported, so that the slot's place
    /// is behind the list.
    scrolled: bool,
    /// The read of where the release of the person's place sits, after rows moved under it.
    /// Until it answers, the table reports that place and not the row now on top.
    keeping: Option<Task<()>>,
    /// The arrow key's step on its way, one at a time: a held key moves as fast as core answers.
    stepping: Option<KeyStep<ArrowPress>>,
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
        cx.observe_in(&rows, window, |table, _, window, cx| table.follow_rows(window, cx)).detach();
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
            scrolled.update_unless_released(cx, |table, cx| table.scrolled(cx));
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
            cover_decodes: HashMap::new(),
            row_focus: HashMap::new(),
            reported: None,
            scrolled: false,
            keeping: None,
            stepping: None,
            focus: cx.focus_handle().tab_stop(true),
        };
        cx.on_focus(&table.focus, window, Self::focus_picked).detach();
        // Rows that came or went above the top one while no table showed moved it.
        table.open_at(&place, cx);
        table.decode_covers(window, cx);
        table
    }

    /// Hand the keyboard from the list to the row of the release the person picked, when the
    /// row is drawn.
    fn focus_picked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = self.slot.read(cx).picked_release(cx);
        let row = picked
            .and_then(|key| self.row_focus.get(key))
            .filter(|row| self.focus.contains(row, window))
            .cloned();
        if let Some(row) = row {
            window.focus(&row, cx);
        }
    }

    /// Tab and Shift-Tab leave a release's row as they leave the list, which is one stop.
    fn leave_row(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.row_focus.values().any(|row| row.is_focused(window)) {
            window.focus(&self.focus, cx);
        }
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
        self.put_below(position, room, cx);
    }

    /// Scroll as far as it takes to show the whole row at `position` below the header pinned
    /// over the rows.
    fn show_below_pinned_header(&mut self, position: usize, cx: &App) {
        self.list.scroll_to_reveal_item(position);
        let header = ImportCandidateTableLayout::header_row_height();
        let top = self.list.logical_scroll_top();
        let above = (top.item_ix..position)
            .fold(-top.offset_in_item, |above, row| above + self.height(row, cx));
        if above < header {
            self.put_below(position, header, cx);
        }
    }

    /// Scroll so that the row at `position` starts `room` below the view's top, or as near as
    /// the list's top lets it.
    fn put_below(&mut self, position: usize, room: Pixels, cx: &App) {
        let (mut top, mut above) = (position, px(0.));
        while above < room && top > 0 {
            top -= 1;
            above += self.height(top, cx);
        }
        let offset = (above - room).max(px(0.));
        self.list.scroll_to(ListOffset { item_ix: top, offset_in_item: offset });
    }

    /// Take the rows the list holds now, keeping the release on top where it is.
    fn follow_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.count_items(cx);
        // A list the person has scrolled since the last report stays where they put it.
        if !self.scrolled {
            self.keep_place(cx);
        }
        self.refresh_views(cx);
        self.decode_covers(window, cx);
        cx.notify();
    }

    /// Decode the cover of each release's row the list's window holds, drawn or not, and end the
    /// loads of the rows it holds no more. A decode of the same cover at the same scale stays.
    fn decode_covers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let scale = window.scale_factor();
        let theme = self.environment.theme.read(cx).theme();
        let delivered: Vec<_> =
            self.rows
                .read(cx)
                .delivered()
                .iter()
                .filter_map(|item| match item {
                    BridgeImportListItem::Candidate { stable_key, row, .. } => {
                        Some((stable_key.clone(), row.cover.clone()?))
                    }
                    BridgeImportListItem::GroupHeader { .. }
                    | BridgeImportListItem::Invalid { .. } => None,
                })
                .collect();
        let mut decodes = std::mem::take(&mut self.cover_decodes);
        for (key, cover) in delivered {
            let kept =
                decodes.remove(&key).filter(|kept| kept.cover == cover && kept.scale == scale);
            let decode = kept.unwrap_or_else(|| {
                let warm = self.environment.warm_cover(cover.clone().into(), theme, scale);
                CoverDecode { cover, scale, _decoding: cx.spawn(async move |_, _| warm.await) }
            });
            self.cover_decodes.insert(key, decode);
        }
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
            table.update_unless_released(cx, |table, cx| {
                let ahead_of_rows = position
                    .and_then(|position| table.rows.read(cx).row(position))
                    .is_some_and(|row| candidate_key(row) != place.candidate_key.as_deref());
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
            });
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
        let picked = self.slot.read(cx).picked_release(cx);
        let held = self.rows.read(cx).delivered().iter().filter_map(candidate_key);
        self.row_focus = held.chain(picked).filter_map(|key| focus.remove_entry(key)).collect();
    }

    /// Take a press of the row that drew `drawn`. A second press of an imported release's row
    /// opens its album.
    fn press(
        &mut self,
        drawn: &DrawnRelease,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A late answer to an arrow key would take the selection from the pressed row.
        self.stepping = None;
        match event.click_count {
            1 => {
                let gesture = SelectionGesture::from_press(event.modifiers, drawn.selected);
                cx.emit(ImportListGesture::Pick { key: drawn.key.clone(), gesture });
            }
            2 => {
                if let Some(release) = &drawn.imported {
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
                self.select_all(cx);
            }
            "up" | "down" if plain => {
                let down = event.keystroke.key == "down";
                self.step(ArrowPress { down, extend: modifiers.shift }, window, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    fn select_all(&mut self, cx: &mut Context<Self>) {
        // A late answer to an arrow key would replace the whole selection with one release.
        self.stepping = None;
        cx.emit(ImportListGesture::SelectAll);
    }

    /// Pick the release above or below the picked one, past any header, as `press` says. With no
    /// picked release in the list, pick the first release in view. While the step before still
    /// reads, `press` waits for it, in place of any press that waited already.
    fn step(&mut self, press: ArrowPress, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(step) = &mut self.stepping {
            step.wait(press);
            return;
        }
        let top = self.list.logical_scroll_top().item_ix;
        let upward = !press.down;
        let Some(answer) = self.slot.update(cx, |slot, cx| {
            if press.extend {
                Some(key_read(slot.extend_beside(top, upward, cx)?, KeyAnswer::Extend))
            } else {
                Some(key_read(slot.release_beside(top, upward, cx)?, KeyAnswer::Move))
            }
        }) else {
            return;
        };
        self.slot.update(cx, ImportListSlot::cancel_reveal);
        let read = cx.spawn_in(window, async move |table, cx| {
            let answer = answer.await;
            table.update_in_unless_released(cx, |table, window, cx| {
                table.finish_step(answer, window, cx)
            });
        });
        self.stepping = Some(KeyStep::new(read));
    }

    /// Take the answer to the step's read: pick its release, with Shift over the range the read
    /// answered, then step from there for the press that waited. A read with no release drops
    /// that press.
    fn finish_step(
        &mut self,
        answer: Option<KeyAnswer>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let waiting = self.stepping.take().and_then(KeyStep::into_waiting);
        let Some(answer) = answer else { return };
        let (release, gesture) = match answer {
            KeyAnswer::Move(release) => {
                let key = release.candidate_key.clone();
                let gesture = SelectionGesture::Replace;
                (release, ImportListGesture::Pick { key, gesture })
            }
            KeyAnswer::Extend(ImportListExtension { release, range }) => {
                let key = release.candidate_key.clone();
                (release, ImportListGesture::Extend { key, range })
            }
        };
        self.step_to(release, gesture, window, cx);
        if let Some(press) = waiting {
            // The pick reaches the selection after this update, and the next step moves from it.
            cx.defer_in(window, move |table, window, cx| table.step(press, window, cx));
        }
    }

    /// Pick `release` and give its row the keys.
    fn step_to(
        &mut self,
        release: ImportListRelease,
        gesture: ImportListGesture,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ImportListRelease { candidate_key: key, position } = release;
        let focus = self.focus_of(&key, cx);
        window.focus(&focus, cx);
        self.show_below_pinned_header(position, cx);
        cx.emit(gesture);
        cx.notify();
    }

    /// What has the keys while the person is on the row of the release at `key`.
    fn focus_of(&mut self, key: &[u8], cx: &mut Context<Self>) -> FocusHandle {
        self.row_focus.entry(key.to_vec()).or_insert_with(|| cx.focus_handle()).clone()
    }

    /// The row of `drawn` as `content` draws it, taking the person's presses.
    fn pressable(
        &self,
        drawn: DrawnRelease,
        content: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .size_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |table, event: &MouseDownEvent, window, cx| {
                    table.press(&drawn, event, window, cx)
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
                let key = row.candidate_key.clone();
                let imported = imported_release(&row).cloned();
                let focus = self.focus_of(&key, cx);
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
                self.pressable(DrawnRelease { key, selected, imported }, content, cx)
            }
            BridgeImportListItem::Invalid { stable_key, invalid_candidate } => {
                let key = invalid_candidate.candidate_key.clone();
                let selected = self.selected.contains(&key);
                let focus = self.focus_of(&key, cx);
                let id = ElementId::Name(stable_key.into());
                let content =
                    InvalidCandidateRow { id, invalid: invalid_candidate, selected, focus }
                        .element(&self.environment, &self.actions, window, cx);
                self.pressable(DrawnRelease { key, selected, imported: None }, content, cx)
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
        let theme = self.environment.theme.read(cx).theme();
        let surface = theme.surfaces().surface;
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
        let list = div()
            .id("import-list")
            .role(Role::List)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .capture_action(cx.listener(|table, _: &FocusNext, window, cx| {
                table.leave_row(window, cx);
            }))
            .capture_action(cx.listener(|table, _: &FocusPrevious, window, cx| {
                table.leave_row(window, cx);
            }))
            .on_action(cx.listener(|table, _: &edit_actions::SelectAll, _, cx| {
                table.select_all(cx);
            }))
            .tab_group()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(surface)
            // Tab reaches the pinned header before the rows under it.
            .child(div().size_full().tab_group().tab_index(1).child(rows.size_full()))
            .child(pinned);
        Ringed::inside_while_focused(list, &self.focus, focus_color(theme))
    }
}
