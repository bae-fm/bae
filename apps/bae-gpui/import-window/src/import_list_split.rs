//! The import list beside its pane, with a divider the person drags to resize the list.
//!
//! The list opens at its ideal width, with the divider's hairline after it, and the divider moves
//! it between its floor and its ceiling, never leaving the pane less than the pane's own floor.
//! The split lays its two sides out by flex, which narrows the list to what the window leaves it.
//! Each side is a view the split was given: a move of the divider lays the two out again and
//! makes no other. The split caches the list's view. It leaves the pane's view uncached, because
//! GPUI draws again every view under a cached view that draws, and the pane caches its own views.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiDivider};
use gpui::{
    canvas, div, prelude::FluentBuilder, px, AnyView, AppContext, Context, DragMoveEvent, Empty,
    Entity, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement, Pixels,
    Point, Render, StatefulInteractiveElement, StyleRefinement, Styled, Window,
};

const FLOOR: Pixels = px(410.);
const IDEAL: Pixels = px(420.);
const CEILING: Pixels = px(460.);

/// The drag of the divider.
struct DraggedDivider;

pub struct ImportListSplit {
    list: AnyView,
    pane: AnyView,
    pane_floor: Pixels,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// The width the person's drags gave the list, which a narrow window shows less of.
    width: Pixels,
    /// The width the list was last laid out at, which a drag starts from.
    shown: Rc<Cell<Pixels>>,
    /// Where the pointer pressed the divider, and the list's width then.
    pressed: (Pixels, Pixels),
}

impl ImportListSplit {
    /// `list` beside `pane`, which is at least `pane_floor` wide.
    pub fn new(
        list: AnyView,
        pane: AnyView,
        pane_floor: Pixels,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        Self {
            list,
            pane,
            pane_floor,
            theme,
            strings,
            width: IDEAL,
            shown: Rc::default(),
            pressed: (px(0.), IDEAL),
        }
    }

    /// Move the divider with the pointer at `pointer`, in a split `total` wide.
    fn drag_to(&mut self, pointer: Pixels, total: Pixels, cx: &mut Context<Self>) {
        let (start, width) = self.pressed;
        let travel = if TextDirection::translated(self.strings.read(cx)).is_rtl() {
            start - pointer
        } else {
            pointer - start
        };
        let ceiling = CEILING.min(total - ThemeSpace::HAIRLINE - self.pane_floor).max(FLOOR);
        let width = (width + travel).max(FLOOR).min(ceiling);
        if self.width != width {
            self.width = width;
            cx.notify();
        }
    }
}

impl Render for ImportListSplit {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let direction = TextDirection::translated(self.strings.read(cx));
        let shown = self.shown.clone();
        let measure = canvas(move |bounds, _, _| shown.set(bounds.size.width), |_, (), _, _| {});
        let list = self.list.clone().cached(StyleRefinement::default().size_full());
        // The grip is wider than the hairline it is centered on.
        let grip_width = ThemeSpace::INLINE * 2.;
        let outset = -(grip_width + ThemeSpace::HAIRLINE) / 2.;
        let grip = div()
            .id("import-split-grip")
            .absolute()
            .top_0()
            .bottom_0()
            .w(grip_width)
            .map(|grip| if direction.is_rtl() { grip.right(outset) } else { grip.left(outset) })
            .occlude()
            .cursor_col_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|split, event: &MouseDownEvent, _, _| {
                    split.pressed = (event.position.x, split.shown.get());
                }),
            )
            .on_drag(DraggedDivider, |_, _: Point<Pixels>, _, cx| cx.new(|_| Empty));
        direction
            .row(div())
            .size_full()
            .overflow_hidden()
            .on_drag_move(cx.listener(|split, event: &DragMoveEvent<DraggedDivider>, _, cx| {
                split.drag_to(event.event.position.x, event.bounds.size.width, cx);
            }))
            .child(
                div()
                    .relative()
                    .h_full()
                    .w(self.width)
                    .min_w(FLOOR)
                    .child(list)
                    .child(measure.absolute().inset_0()),
            )
            .child(div().flex_none().h_full().child(GpuiDivider::vertical().element(theme, window)))
            .child(
                div()
                    .relative()
                    .h_full()
                    .flex_1()
                    .min_w(self.pane_floor)
                    .child(self.pane.clone())
                    .child(grip),
            )
    }
}
