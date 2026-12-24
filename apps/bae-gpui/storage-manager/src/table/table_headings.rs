//! The column headings: a press sorts, a drag moves or resizes a column, a double-click on a
//! column's edge fits it, and the menu button shows and hides columns.

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
    BridgeSortDirection, BridgeStorageSort,
};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::shot_text,
    view_work_counter::ViewWorkCounter,
    GpuiMenuItem, MenuEntry, MenuKind, MenuPlacement, MenuRequest,
};
use bae_gpui_components::line_width;
use bae_gpui_storage_cells::{StorageColumnPlace, StorageTableColumn};
use gpui::{
    canvas, div, prelude::FluentBuilder, px, App, AppContext, ClickEvent, Context, Div,
    DragMoveEvent, Empty, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, Render, Role, SharedString, Stateful, StatefulInteractiveElement,
    Styled, Window,
};

use super::{column_cell, GpuiTable, HEADING_HEIGHT};

/// How wide the strip over a column's edge that resizes it is.
const RESIZE_STRIP: Pixels = px(6.);

/// The column whose heading the pointer drags to another place.
struct DraggedColumn(StorageTableColumn);

/// The column whose edge the pointer drags.
struct ResizedColumn(StorageTableColumn);

/// The heading under the pointer while it drags.
struct HeadingPreview {
    title: SharedString,
    theme: GpuiTheme,
}

impl Render for HeadingPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .px(ThemeSpace::COMPACT)
            .py(ThemeSpace::LINE)
            .rounded(ThemeRadius::CHIP)
            .bg(self.theme.surfaces().missing_art)
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(self.title.clone())
    }
}

impl<H: ImageCore> GpuiTable<H> {
    pub(super) fn headings(
        &self,
        places: &[StorageColumnPlace],
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let titles: Vec<SharedString> =
            places.iter().map(|place| place.column.title(strings).into_owned().into()).collect();
        let headings = places.iter().zip(titles).enumerate().map(|(index, (place, title))| {
            let column = place.column;
            let ascending = (self.sort.field == column.sort_field())
                .then_some(self.sort.direction == BridgeSortDirection::Ascending);
            let words = direction
                .row(div())
                .size_full()
                .items_center()
                .gap(ThemeSpace::INLINE)
                .px(ThemeSpace::COMPACT)
                .when(column.numeric(), |view| view.justify_end())
                .child(
                    div()
                        .min_w_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        // GPUI rounds a text's box up to a whole point, so a heading at the
                        // trailing edge ends its glyphs at the box's end.
                        .when(column.numeric() && !direction.is_rtl(), |words| words.text_right())
                        .child(shot_text(title.clone(), cx)),
                )
                .children(ascending.map(|ascending| {
                    let icon = if ascending { "expand_less.svg" } else { "expand_more.svg" };
                    let color = theme.color(GpuiThemeColor::TEXT_SECONDARY);
                    symbol(icon, GpuiThemeIcon::BADGE.symbol_size(), color)
                }));
            let focus = &self.sort_focus[column as usize];
            let id = ("storage-sort", column as usize);
            let control = Control::new(id, title.clone(), focus);
            let view = control.element(words, Role::Button, theme);
            let table = cx.weak_entity();
            let press = move |window: &mut Window, cx: &mut App| {
                // A released table is no longer on screen.
                drop(table.update(cx, |table, cx| table.sort_by(column, window, cx)));
            };
            let heading = direction
                .row(div())
                .id(("storage-heading", column as usize))
                .role(Role::ColumnHeader)
                .aria_label(title.clone())
                .size_full()
                .when(index > 0, |view| {
                    // The hairline is on the heading's leading edge.
                    let view =
                        if direction.is_rtl() { view.border_r_1() } else { view.border_l_1() };
                    view.border_color(theme.color(GpuiThemeColor::HAIRLINE))
                })
                .child(control.pressed_button(view, false, press, cx))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|table, event: &MouseDownEvent, window, cx| {
                        table.open_columns_menu(event.position, window, cx)
                    }),
                )
                .on_drag(DraggedColumn(column), move |_, _: Point<Pixels>, _, cx| {
                    let title = title.clone();
                    cx.new(|_| HeadingPreview { title, theme })
                });
            let edge = div()
                .id(("storage-heading-edge", column as usize))
                .absolute()
                .top_0()
                .bottom_0()
                .w(RESIZE_STRIP)
                .map(|edge| if direction.is_rtl() { edge.left_0() } else { edge.right_0() })
                .occlude()
                .cursor_col_resize()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |table, event: &MouseDownEvent, _, _| {
                        let from = event.position.x;
                        table.press_edge(column, from);
                    }),
                )
                .on_drag(ResizedColumn(column), |_, _: Point<Pixels>, _, cx| cx.new(|_| Empty))
                .on_click(cx.listener(move |table, event: &ClickEvent, window, cx| {
                    if event.click_count() == 2 {
                        table.fit(column, window, cx);
                    }
                }));
            column_cell(place, self.held_release_width())
                .id(("storage-heading-place", column as usize))
                .relative()
                .h_full()
                .child(heading)
                .child(edge)
                .when(column == StorageTableColumn::Release, |cell| {
                    let shown = self.release_shown.clone();
                    let measure =
                        canvas(move |bounds, _, _| shown.set(bounds.size.width), |_, _, _, _| {});
                    cell.child(measure.absolute().inset_0())
                })
                .on_drag_move(cx.listener(
                    move |table, event: &DragMoveEvent<ResizedColumn>, _, cx| {
                        // Every heading hears the move, and the dragged one answers it.
                        if event.drag(cx).0 == column {
                            table.drag_edge(event.event.position.x, direction.is_rtl(), cx);
                        }
                    },
                ))
                .on_drop(cx.listener(move |table, dragged: &DraggedColumn, window, cx| {
                    table.arrange(table.layout.moving(dragged.0, column), cx);
                    table.save_layout(window, cx);
                }))
        });
        direction
            .row(GpuiThemeTextStyle::DETAIL.styled_div(true))
            .id("storage-headings")
            .role(Role::Row)
            .flex_none()
            .w_full()
            .h(HEADING_HEIGHT)
            .relative()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .children(headings)
            // The hairline lies over the headings, which keep the row's whole height.
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(1.))
                    .bg(theme.color(GpuiThemeColor::HAIRLINE)),
            )
    }

    /// Sort by `column`, ascending first and the other way while the list sorts by it.
    fn sort_by(&mut self, column: StorageTableColumn, window: &mut Window, cx: &mut Context<Self>) {
        let ascending = BridgeSortDirection::Ascending;
        let by_it = self.sort.field == column.sort_field();
        let direction = match by_it && self.sort.direction == ascending {
            true => BridgeSortDirection::Descending,
            false => ascending,
        };
        let sort = BridgeStorageSort { field: column.sort_field(), direction };
        let handlers = self.handlers.clone();
        window.defer(cx, move |window, cx| (handlers.sort)(sort, window, cx));
    }

    /// Make `column` as wide as its heading and the cells on screen.
    fn fit(&mut self, column: StorageTableColumn, window: &mut Window, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        let style = GpuiThemeTextStyle::DETAIL;
        let font = style.font_for(strings.locales().translation());
        let title = column.title(strings).into_owned().into();
        let mut width = line_width(title, font, style.size, window) + ThemeSpace::COMPACT * 2.;
        if self.sort.field == column.sort_field() {
            width += ThemeSpace::INLINE + GpuiThemeIcon::BADGE.symbol_size();
        }
        if let Some(widest) = self.widest_cell_on_screen(column, window, cx) {
            width = width.max(widest + ThemeSpace::INLINE * 2.);
        }
        self.arrange(self.layout.resizing(column, f32::from(width)), cx);
        self.save_layout(window, cx);
    }

    pub(super) fn resize(
        &mut self,
        column: StorageTableColumn,
        width: f32,
        cx: &mut Context<Self>,
    ) {
        self.arrange(self.layout.resizing(column, width), cx);
    }

    fn open_columns_menu(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        window.prevent_default();
        let strings = self.strings.read(cx);
        let entries = StorageTableColumn::ALL
            .into_iter()
            .map(|column| {
                let shown = !self.layout.is_hidden(column);
                let table = cx.weak_entity();
                let title = column.title(strings).into_owned();
                let item = GpuiMenuItem::new(title, move |window, cx| {
                    let chosen = table.update(cx, |table, cx| {
                        table.arrange(table.layout.setting(column, shown), cx);
                        table.save_layout(window, cx);
                    });
                    if let Err(error) = chosen {
                        tracing::debug!(%error, "The columns menu outlived its table");
                    }
                });
                MenuEntry::Item(item.checked(shown).enabled(column.hideable()))
            })
            .collect();
        let request = MenuRequest {
            entries,
            kind: MenuKind::Menu,
            placement: MenuPlacement::At(at),
            highlighted: None,
        };
        self.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx));
    }
}
