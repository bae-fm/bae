//! The Storage Manager's table of releases.

mod row_menu;
mod table_headings;

use std::{collections::BTreeSet, future::Future, ops::Range, pin::Pin, rc::Rc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeOpacity, ThemeRadius,
        ThemeSpace,
    },
    BridgeError, BridgeStorageListExtension, BridgeStorageListRelease, BridgeStorageRow,
    BridgeStorageSort,
};
use bae_gpui_bae_kit_services::{ImageCore, ListAnchor, StorageManagerStore};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, ArrowPress, KeyStep, MenuEntry, MenuKind, MenuPlacement,
    MenuRequest, PresentationId, Presentations, WindowAction,
};
use bae_gpui_components::GpuiPlaceholderLine;
use bae_gpui_storage_cells::{
    GpuiStorageCell, StorageCellParts, StorageColumnPlace, StorageTableColumn, StorageTableLayout,
    StorageTableLayoutFile,
};
use gpui::{
    div, point, prelude::FluentBuilder, px, size, uniform_list, AnyElement, AnyView, App,
    AppContext, Bounds, Context, Div, Empty, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Render, Role, ScrollEvent, ScrollStrategy, StatefulInteractiveElement, StyleRefinement,
    Styled, Subscription, Task, UniformListDecoration, UniformListScrollHandle, Window,
};

use self::row_menu::{row_menu_lines, MenuOffer, MenuReleases};
use crate::StorageActionTargets;
pub use row_menu::RowActions;

const HEADING_HEIGHT: Pixels = px(28.);
const ROW_HEIGHT: Pixels = px(28.);

type SortHandler = Box<dyn Fn(BridgeStorageSort, &mut Window, &mut App)>;
type ReleaseHandler = Box<dyn Fn(String, &mut Window, &mut App)>;
type FailureHandler = Box<dyn Fn(BridgeError, &mut Window, &mut App)>;

/// Where the table sends what it can't settle itself. Each runs once the table's own update is
/// over, so that it may show the table what changed.
pub struct TableHandlers {
    /// A press on a heading asks for this sort.
    pub sort: SortHandler,
    /// A double-click on this release opens the inspector or closes it.
    pub double_click: ReleaseHandler,
    /// The menu's *Inspect* opens the inspector on this release.
    pub inspect: ReleaseHandler,
    /// The column layout could not be read or saved.
    pub layout_failed: FailureHandler,
}

/// What the table draws with and calls.
pub struct TableParts {
    pub strings: Entity<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
    /// The window's, which shows the menus.
    pub stack: Entity<Presentations>,
    pub actions: Rc<dyn RowActions>,
    pub layout_file: StorageTableLayoutFile,
}

/// The rows on screen as last told to the store.
#[derive(PartialEq)]
struct Seen {
    range: Range<usize>,
    /// The release of the top row, none while it is being read.
    top: Option<String>,
    /// How far past the top row's top edge the view has scrolled.
    offset: Pixels,
}

/// The cells of one release's row, by column.
type RowCells<H> = Vec<(StorageTableColumn, Entity<GpuiStorageCell<H>>)>;

/// A drag of a column's edge.
struct EdgeDrag {
    column: StorageTableColumn,
    /// Where the pointer pressed.
    from: Pixels,
    /// How wide the column showed at the press.
    width: Pixels,
    /// How wide the release column keeps while the edge is dragged.
    release: Pixels,
}

/// A key that acts on a release which a read of the list finds.
#[derive(Clone, Copy)]
enum TableKey {
    Arrow(ArrowPress),
    Menu,
}

/// What core answered the read of a key.
enum KeyAnswer {
    /// The release the Menu key opens the menu of.
    Menu(BridgeStorageListRelease),
    /// The release an arrow key picks.
    Move(BridgeStorageListRelease),
    /// What a Shift press of an arrow key selects.
    Extend(BridgeStorageListExtension),
}

type KeyRead = Pin<Box<dyn Future<Output = Option<KeyAnswer>>>>;

/// `read`, answering what `answer` makes of what it found.
fn key_read<Found: 'static>(read: Task<Option<Found>>, answer: fn(Found) -> KeyAnswer) -> KeyRead {
    Box::pin(async move { read.await.map(answer) })
}

/// The row of the list that shows `release`.
fn row_of(release: &BridgeStorageListRelease) -> usize {
    usize::try_from(release.position).expect("a position of the list fits in memory")
}

/// A release's row as the table drew it, which a press of the row acts on.
struct DrawnRelease {
    row: BridgeStorageRow,
    selected: bool,
}

/// The releases of the Storage Manager's list under their column headings. It reads the rows on
/// screen from the store, which the window gives its list first.
pub struct GpuiTable<H: ImageCore> {
    manager: Entity<StorageManagerStore>,
    cells: StorageCellParts<H>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    stack: Entity<Presentations>,
    actions: Rc<dyn RowActions>,
    handlers: Rc<TableHandlers>,
    layout: StorageTableLayout,
    layout_file: StorageTableLayoutFile,
    /// Whether the layout changed since it was saved, as it does while an edge is dragged.
    unsaved: bool,
    edge_drag: Option<EdgeDrag>,
    sort: BridgeStorageSort,
    /// The rows that have come into view, by release id.
    rows: std::collections::HashMap<String, RowCells<H>>,
    scroll: UniformListScrollHandle,
    seen: Option<Seen>,
    /// The read of a key press on its way, one at a time: a held arrow key moves as fast as
    /// core answers.
    stepping: Option<KeyStep<TableKey>>,
    /// How wide the release column's heading last showed.
    release_shown: Rc<std::cell::Cell<Pixels>>,
    /// The open menu that waits for core's answer about the selection, and the release of the
    /// row it opened on.
    waiting_menu: Option<(PresentationId, String)>,
    focus: FocusHandle,
    /// Each column heading's sort button, by column.
    sort_focus: [FocusHandle; StorageTableColumn::ALL.len()],
    _subscriptions: [Subscription; 3],
    _list: Option<Subscription>,
}

impl<H: ImageCore> GpuiTable<H> {
    pub fn new(
        manager: Entity<StorageManagerStore>,
        cells: StorageCellParts<H>,
        parts: TableParts,
        handlers: TableHandlers,
        sort: BridgeStorageSort,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let TableParts { strings, theme, stack, actions, layout_file } = parts;
        let handlers = Rc::new(handlers);
        let layout = match layout_file.read() {
            Ok(layout) => layout,
            Err(error) => {
                tracing::warn!(%error, "Could not read the storage columns");
                let failed = handlers.clone();
                let error = BridgeError::config(error.to_string());
                window.defer(cx, move |window, cx| (failed.layout_failed)(error, window, cx));
                StorageTableLayout::standard()
            }
        };
        let subscriptions = [
            cx.observe_in(&manager, window, |table, _, _, cx| table.selection_changed(cx)),
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
        ];
        let list = StorageManagerStore::observe_list(&manager, Self::list_changed, cx);
        Self {
            manager,
            cells,
            strings,
            theme,
            stack,
            actions,
            handlers,
            layout,
            layout_file,
            unsaved: false,
            edge_drag: None,
            sort,
            rows: Default::default(),
            scroll: UniformListScrollHandle::new(),
            seen: None,
            stepping: None,
            release_shown: Rc::default(),
            waiting_menu: None,
            focus: cx.focus_handle().tab_stop(true),
            sort_focus: std::array::from_fn(|_| cx.focus_handle()),
            _subscriptions: subscriptions,
            _list: list,
        }
    }

    /// Mark the heading of `sort`, which the list sorts by now.
    pub fn show_sort(&mut self, sort: BridgeStorageSort, cx: &mut Context<Self>) {
        if self.sort != sort {
            self.sort = sort;
            cx.notify();
        }
    }

    /// Keep the top row where it is, and show the new rows in the cells that stay on screen.
    fn list_changed(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let restore = self.manager.read(cx).anchor_position(cx);
        if let Some((position, offset)) = restore {
            let base = self.scroll.0.borrow().base_handle.clone();
            let top = ROW_HEIGHT * position as f32 + offset;
            base.set_offset(point(base.offset().x, -top));
        }
        let Some(seen) = &self.seen else { return };
        let start = restore.map_or(seen.range.start, |(position, _)| position);
        let manager = self.manager.read(cx);
        let shown: Vec<_> = (start..start + seen.range.len())
            .filter_map(|position| manager.row(position, cx).cloned())
            .collect();
        let mut kept = std::collections::HashMap::new();
        for row in shown {
            if let Some(cells) = self.rows.remove(&row.release.id) {
                for (_, cell) in &cells {
                    cell.update(cx, |cell, cx| cell.bind(&row, cx));
                }
                kept.insert(row.release.id, cells);
            }
        }
        // A row that left the screen gets new cells when it comes back.
        self.rows = kept;
    }

    /// The rows on screen changed: tell the store, and end the cells of the rows that left.
    fn report(&mut self, range: Range<usize>, scroll: Point<Pixels>, cx: &mut Context<Self>) {
        let manager = self.manager.read(cx);
        let id_at = |position| manager.row(position, cx).map(|row| row.release.id.clone());
        let top = id_at(range.start);
        // The list measures its first row whether or not that row is on screen.
        let kept: BTreeSet<String> = range.clone().chain([0]).filter_map(id_at).collect();
        self.rows.retain(|id, _| kept.contains(id));
        let offset = -scroll.y - ROW_HEIGHT * range.start as f32;
        let seen = Seen { range, top, offset };
        if self.seen.as_ref() == Some(&seen) {
            return;
        }
        let anchor = seen.top.clone().map(|id| ListAnchor {
            id,
            position: seen.range.start,
            offset: seen.offset,
        });
        let range = seen.range.clone();
        self.seen = Some(seen);
        self.manager.update(cx, |manager, cx| manager.set_visible(range, anchor, cx));
    }

    /// The width of the widest cell of `column` in the rows on screen, none while none shows.
    fn widest_cell_on_screen(
        &self,
        column: StorageTableColumn,
        window: &Window,
        cx: &App,
    ) -> Option<Pixels> {
        let seen = self.seen.as_ref()?;
        let manager = self.manager.read(cx);
        seen.range
            .clone()
            .filter_map(|position| self.rows.get(&manager.row(position, cx)?.release.id))
            .filter_map(|cells| cells.iter().find(|(shown, _)| *shown == column))
            .map(|(_, cell)| cell.read(cx).content_width(window, cx))
            .reduce(|widest, width| widest.max(width))
    }

    fn arrange(&mut self, layout: StorageTableLayout, cx: &mut Context<Self>) {
        if self.layout != layout {
            self.layout = layout;
            self.unsaved = true;
            cx.notify();
        }
    }

    /// Save a changed layout. The table keeps showing it when it can't be saved.
    fn save_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.unsaved) {
            return;
        }
        if let Err(error) = self.layout_file.write(&self.layout) {
            tracing::warn!(%error, "Could not save the storage columns");
            let handlers = self.handlers.clone();
            let error = BridgeError::config(error.to_string());
            window.defer(cx, move |window, cx| (handlers.layout_failed)(error, window, cx));
        }
    }

    /// The width the release column keeps while an edge is dragged, so that the edge follows the
    /// pointer.
    fn held_release_width(&self) -> Option<Pixels> {
        Some(self.edge_drag.as_ref()?.release)
    }

    /// The pointer pressed `column`'s edge at `from`.
    fn press_edge(&mut self, column: StorageTableColumn, from: Pixels) {
        let release = self.release_shown.get();
        let width = match column {
            StorageTableColumn::Release => release,
            _ => px(self.column_width(column)),
        };
        self.edge_drag = Some(EdgeDrag { column, from, width, release });
    }

    /// The pointer moved a dragged edge to `at`.
    fn drag_edge(&mut self, at: Pixels, rtl: bool, cx: &mut Context<Self>) {
        let Some(drag) = &self.edge_drag else { return };
        let (column, moved) = (drag.column, at - drag.from);
        let width = if rtl { drag.width - moved } else { drag.width + moved };
        self.resize(column, f32::from(width), cx);
        if column == StorageTableColumn::Release {
            let release = px(self.column_width(column));
            if let Some(drag) = &mut self.edge_drag {
                drag.release = release;
            }
        }
    }

    /// The width the layout gives `column`.
    fn column_width(&self, column: StorageTableColumn) -> f32 {
        let places = self.layout.places();
        let place = places.iter().find(|place| place.column == column);
        place.expect("a layout has every column").width
    }

    /// The pointer let go of a dragged edge or another press: keep a changed layout.
    fn end_edge_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edge_drag.take().is_some() {
            cx.notify();
        }
        self.save_layout(window, cx);
    }

    fn select(&mut self, release: String, cx: &mut Context<Self>) {
        let selected = BTreeSet::from([release]);
        self.manager.update(cx, |manager, cx| manager.select(selected, cx));
    }

    /// Pick the release of the `drawn` row with `modifiers` held.
    fn pick(&mut self, drawn: &DrawnRelease, modifiers: Modifiers, cx: &mut Context<Self>) {
        let id = drawn.row.release.id.clone();
        if modifiers.shift {
            self.manager.update(cx, |manager, cx| manager.extend_to(id, cx));
        } else if modifiers.secondary(cx) {
            let selected = !drawn.selected;
            self.manager.update(cx, |manager, cx| manager.set_release_selected(id, selected, cx));
        } else {
            self.select(id, cx);
        }
    }

    /// Take a press of the row that drew `drawn`.
    fn press(
        &mut self,
        drawn: &DrawnRelease,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A late answer to a key would take the selection from the pressed row.
        self.stepping = None;
        window.focus(&self.focus, cx);
        match event.click_count {
            1 => self.pick(drawn, event.modifiers, cx),
            2 => {
                let id = drawn.row.release.id.clone();
                let handlers = self.handlers.clone();
                window.defer(cx, move |window, cx| (handlers.double_click)(id, window, cx));
            }
            _ => {}
        }
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let plain = !modifiers.control && !modifiers.alt && !modifiers.platform;
        match key {
            "a" if modifiers.secondary(cx) && !modifiers.shift && !modifiers.alt => {
                // A late answer to a key would replace the whole selection with one release.
                self.stepping = None;
                self.manager.update(cx, |manager, cx| manager.select_all(cx));
            }
            "up" | "down" if plain => {
                let down = key == "down";
                let press = ArrowPress { down, extend: modifiers.shift };
                self.step(TableKey::Arrow(press), window, cx);
            }
            "menu" if !modifiers.modified() => self.step(TableKey::Menu, window, cx),
            "f10" if plain && modifiers.shift => self.step(TableKey::Menu, window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Act on the release that `key` asks for, wherever the list is scrolled. The release above
    /// or below the picked one is an arrow key's, and the picked one is the Menu key's, or the
    /// first in view when the person picked none. While the read of the press before still runs,
    /// `key` waits for it, in place of any press that waited already.
    fn step(&mut self, key: TableKey, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(step) = &mut self.stepping {
            step.wait(key);
            return;
        }
        let top = self.seen.as_ref().map_or(0, |seen| seen.range.start);
        let answer = self.manager.update(cx, |manager, cx| match key {
            TableKey::Arrow(press) => {
                let releases = manager.releases_to_move_from();
                let upward = !press.down;
                if press.extend {
                    let read = manager.extend_beside(releases, top, upward, cx)?;
                    Some(key_read(read, KeyAnswer::Extend))
                } else {
                    let read = manager.release_beside(releases, top, upward, cx)?;
                    Some(key_read(read, KeyAnswer::Move))
                }
            }
            TableKey::Menu => {
                let read = match manager.picked_release() {
                    Some(picked) => manager.release_listed(picked.to_string(), cx),
                    None => manager.release_beside(Vec::new(), top, false, cx),
                };
                Some(key_read(read?, KeyAnswer::Menu))
            }
        });
        let Some(answer) = answer else { return };
        let read = cx.spawn_in(window, async move |table, cx| {
            let answer = answer.await;
            drop(table.update_in(cx, |table, window, cx| table.finish_step(answer, window, cx)));
        });
        self.stepping = Some(KeyStep::new(read));
    }

    /// Take the answer to a key's read. An arrow key picks its release, with Shift over the
    /// range the read answered, and scrolls to it, then the press that waited steps from there.
    /// A read with no release drops that press, and so does the Menu key's: the open menu has
    /// the keys.
    fn finish_step(
        &mut self,
        answer: Option<KeyAnswer>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let waiting = self.stepping.take().and_then(KeyStep::into_waiting);
        let Some(answer) = answer else { return };
        cx.notify();
        match answer {
            KeyAnswer::Menu(release) => {
                let position = row_of(&release);
                return self.open_menu_under(release.release_id, position, window, cx);
            }
            KeyAnswer::Move(release) => {
                self.scroll.scroll_to_item(row_of(&release), ScrollStrategy::Nearest);
                self.select(release.release_id, cx);
            }
            KeyAnswer::Extend(extension) => {
                self.scroll.scroll_to_item(row_of(&extension.release), ScrollStrategy::Nearest);
                self.manager.update(cx, |manager, cx| manager.take_extension(extension, cx));
            }
        }
        if let Some(key) = waiting {
            self.step(key, window, cx);
        }
    }

    /// Scroll to the row of `release` at `position` and open its menu under it: on the selection
    /// when the release is in it, else on the release alone, which it selects. The row need not
    /// be read.
    fn open_menu_under(
        &mut self,
        release: String,
        position: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The menu needs its place now, so the table scrolls here and not at the next layout.
        let base = self.scroll.0.borrow().base_handle.clone();
        let view = base.bounds();
        let top = ROW_HEIGHT * position as f32;
        let offset = base.offset().y.max(-top).min(view.size.height - top - ROW_HEIGHT);
        base.set_offset(point(base.offset().x, offset));
        let at = view.origin + point(ThemeSpace::EDGE, top + ROW_HEIGHT + offset);
        self.manager.update(cx, |manager, cx| manager.select_unless_selected(release.clone(), cx));
        let offer = self.selection_offer(cx);
        // A menu opened from the keyboard starts on its first line.
        self.show_menu(release, offer, at, Some(0), window, cx);
    }

    /// The menu of the `drawn` row: on the selection when the row is in it, else on the row
    /// alone, which it selects.
    fn open_menu(
        &mut self,
        drawn: &DrawnRelease,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let row = &drawn.row;
        let id = row.release.id.clone();
        let offer = match drawn.selected {
            true => self.selection_offer(cx),
            false => {
                let offer = MenuOffer::Releases(MenuReleases::new(
                    vec![id.clone()],
                    row.release.storage_actions.clone(),
                    row.cancel_only,
                    StorageActionTargets::Release {
                        release_id: id.clone(),
                        title: row.album.title.clone(),
                    },
                ));
                self.select(id.clone(), cx);
                offer
            }
        };
        self.show_menu(id, offer, at, None, window, cx);
    }

    /// Show the menu of the row of `clicked` with what `offer` gives, at `at`, on the line
    /// `highlighted`.
    fn show_menu(
        &mut self,
        clicked: String,
        offer: MenuOffer,
        at: Point<Pixels>,
        highlighted: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        let waits = matches!(offer, MenuOffer::Reading);
        let entries = self.menu_lines(clicked.clone(), offer, cx);
        let request = MenuRequest {
            entries,
            kind: MenuKind::Menu,
            placement: MenuPlacement::At(at),
            highlighted,
        };
        let menu = self.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx));
        self.waiting_menu = menu.filter(|_| waits).map(|menu| (menu, clicked));
    }

    /// What the menu of a selected row offers on the selection.
    fn selection_offer(&self, cx: &App) -> MenuOffer {
        let manager = self.manager.read(cx);
        if !manager.selection_answered() {
            return MenuOffer::Reading;
        }
        let Some(held) = manager.held_selection() else { return MenuOffer::Nothing };
        MenuOffer::Releases(MenuReleases::new(
            held.release_ids.clone(),
            held.actions.clone(),
            held.cancel_only,
            StorageActionTargets::Selection(self.manager.clone()),
        ))
    }

    fn menu_lines(
        &self,
        clicked: String,
        offer: MenuOffer,
        cx: &mut Context<Self>,
    ) -> Vec<MenuEntry> {
        let handlers = self.handlers.clone();
        let inspect: WindowAction = Rc::new(move |window, cx| {
            let (handlers, clicked) = (handlers.clone(), clicked.clone());
            window.defer(cx, move |window, cx| (handlers.inspect)(clicked, window, cx));
        });
        let strings = self.strings.read(cx);
        row_menu_lines(inspect, offer, self.actions.clone(), strings)
    }

    /// Draw the selection, and give an open menu that waits for core's answer its lines.
    fn selection_changed(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let Some((presented, clicked)) = self.waiting_menu.clone() else { return };
        let Some(menu) = self.stack.read(cx).menu(presented) else {
            self.waiting_menu = None;
            return;
        };
        let offer = self.selection_offer(cx);
        if !matches!(offer, MenuOffer::Reading) {
            let lines = self.menu_lines(clicked, offer, cx);
            menu.update(cx, |menu, cx| menu.show(lines, cx));
            self.waiting_menu = None;
        }
    }

    fn row_elements(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = self.theme.read(cx).theme();
        let direction = TextDirection::translated(self.strings.read(cx));
        let places = self.shown_places();
        range.map(|position| self.row_element(position, &places, direction, theme, cx)).collect()
    }

    fn row_element(
        &mut self,
        position: usize,
        places: &[StorageColumnPlace],
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let release = self.held_release_width();
        let manager = self.manager.read(cx);
        let row = manager.row(position, cx);
        let selected = row.is_some_and(|row| manager.selected().contains(&row.release.id));
        let line = direction
            .row(div())
            .id(("storage-row", position))
            .role(Role::Row)
            .aria_selected(selected)
            .w_full()
            .h(ROW_HEIGHT)
            .rounded(ThemeRadius::CHIP)
            .when(position % 2 == 1, |line| line.bg(theme.color(GpuiThemeColor::HOVER)))
            .relative()
            .when(selected, |line| {
                let tint = theme.accent().opacity(ThemeOpacity::TINT);
                line.child(div().absolute().inset_0().rounded(ThemeRadius::CHIP).bg(tint))
            });
        let Some(row) = row else {
            return line
                .children(places.iter().map(|place| {
                    let cell = column_cell(place, release).h_full().px(ThemeSpace::INLINE).flex();
                    let named = place.column == StorageTableColumn::Release;
                    cell.items_center().when(named, |cell| {
                        let bar = GpuiPlaceholderLine {
                            size: size(px(180.), px(14.)),
                            radius: ThemeRadius::BAR,
                        };
                        cell.child(bar.element(theme))
                    })
                }))
                .into_any_element();
        };
        let drawn = Rc::new(DrawnRelease { row: row.clone(), selected });
        let cells = self.cells_of(&drawn.row, places, cx);
        let pressed = drawn.clone();
        line.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |table, event: &MouseDownEvent, window, cx| {
                table.press(&pressed, event, window, cx)
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |table, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
                // A late answer to a key would take the selection from the pressed row.
                table.stepping = None;
                table.open_menu(&drawn, event.position, window, cx);
            }),
        )
        .children(places.iter().zip(cells).map(|(place, cell)| {
            column_cell(place, release)
                .h_full()
                .px(ThemeSpace::INLINE)
                .overflow_hidden()
                .child(AnyView::from(cell).cached(StyleRefinement::default().size_full()))
        }))
        .into_any_element()
    }

    /// The cells of `row` under `places`, made as they first show.
    fn cells_of(
        &mut self,
        row: &BridgeStorageRow,
        places: &[StorageColumnPlace],
        cx: &mut Context<Self>,
    ) -> Vec<Entity<GpuiStorageCell<H>>> {
        let parts = &self.cells;
        let cells = self.rows.entry(row.release.id.clone()).or_default();
        places
            .iter()
            .map(|place| {
                if let Some((_, cell)) = cells.iter().find(|(column, _)| *column == place.column) {
                    return cell.clone();
                }
                let (column, row) = (place.column, row.clone());
                let parts = parts.clone();
                let cell = cx.new(|cx| GpuiStorageCell::new(column, row, parts, cx));
                cells.push((column, cell.clone()));
                cell
            })
            .collect()
    }

    fn shown_places(&self) -> Vec<StorageColumnPlace> {
        self.layout.places().iter().filter(|place| !place.hidden).copied().collect()
    }
}

/// The part of a row or of the headings that one column takes. The release column takes the
/// width the others leave, but the `held` width while an edge is dragged.
fn column_cell(place: &StorageColumnPlace, held: Option<Pixels>) -> Div {
    let width = px(place.width);
    match (place.column, held) {
        (StorageTableColumn::Release, Some(held)) => div().w(held).flex_none(),
        (StorageTableColumn::Release, None) => {
            div().min_w(width).flex_basis(width).flex_grow(1.).flex_shrink_0()
        }
        _ => div().min_w(width).w(width).flex_none(),
    }
}

/// Tells the table which rows the list draws.
struct SeenRows<H: ImageCore>(Entity<GpuiTable<H>>);

impl<H: ImageCore> UniformListDecoration for SeenRows<H> {
    fn compute(
        &self,
        visible_range: Range<usize>,
        _: Bounds<Pixels>,
        scroll_offset: Point<Pixels>,
        _: Pixels,
        _: usize,
        _: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.0.update(cx, |table, cx| table.report(visible_range, scroll_offset, cx));
        Empty.into_any_element()
    }
}

impl<H: ImageCore> Render for GpuiTable<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let places = self.shown_places();
        let release = self.held_release_width();
        let width = places
            .iter()
            .map(|place| match (place.column, release) {
                (StorageTableColumn::Release, Some(held)) => held,
                _ => px(place.width),
            })
            .fold(Pixels::ZERO, |a, b| a + b);
        let count = self.manager.read(cx).position_count(cx);
        let headings = self.headings(&places, theme, window, cx);
        let rows = uniform_list("storage-rows", count, cx.processor(Self::row_elements))
            .track_scroll(&self.scroll)
            .with_decoration(SeenRows(cx.entity()))
            // A late answer to a key would scroll the list back from where the person
            // scrolled it.
            .on_scroll(cx.listener(|table, _: &ScrollEvent, _, _| table.stepping = None))
            .flex_1()
            .min_h_0();
        div()
            .id("storage-table")
            .role(Role::Table)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|table, _: &MouseUpEvent, window, cx| table.end_edge_drag(window, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|table, _: &MouseUpEvent, window, cx| table.end_edge_drag(window, cx)),
            )
            .size_full()
            .overflow_x_scroll()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .font_weight(GpuiThemeTextStyle::BODY.weight)
            .child(
                div().flex().flex_col().h_full().w_full().min_w(width).child(headings).child(rows),
            )
    }
}
