//! The side of the main window's title bar that ends at the window's buttons.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{text_direction::TextDirection, theme::ThemeSpace};
use gpui::{
    point, px, relative, size, AnyElement, AnyView, App, AvailableSpace, Bounds, Element,
    ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Point, Style,
    StyleRefinement, Styled, Window,
};

use crate::search_field::{SEARCH_HEIGHT, SEARCH_WIDTH};

/// Where the title bar's search field is, measured from the window's trailing edge, so that a
/// change of the window's width leaves it as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SearchFieldPlace {
    /// The bar's direction, which gives the window's trailing edge.
    direction: TextDirection,
    /// How far the field ends from the window's trailing edge.
    trailing_inset: Pixels,
    /// How far the field starts below the window's top.
    pub top: Pixels,
    pub width: Pixels,
    pub height: Pixels,
    /// How far the title bar that holds the field ends below the window's top.
    pub bar_bottom: Pixels,
}

impl SearchFieldPlace {
    /// The left edge of a box `width` wide that ends where the field does.
    pub fn left_ending_with_field(&self, window: &Window, width: Pixels) -> Pixels {
        self.direction.left_from_trailing(viewport(window), self.trailing_inset, width)
    }
}

fn viewport(window: &Window) -> Bounds<Pixels> {
    Bounds::new(Point::default(), window.viewport_size())
}

/// The search field and the controls after it, at the end of the room they are given. The
/// field is as wide as a search field gets, or narrower where the controls leave it less, and
/// what is left before it drags the window.
pub(crate) struct TitleTrailing {
    pub direction: TextDirection,
    pub drag: AnyElement,
    pub search: Option<AnyView>,
    pub controls: AnyElement,
    pub controls_room: Pixels,
    pub search_place: Rc<Cell<Option<SearchFieldPlace>>>,
}

impl Element for TitleTrailing {
    type RequestLayoutState = ();
    /// The search field as this draw placed it.
    type PrepaintState = Option<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style { flex_grow: 1., ..Style::default() };
        style.min_size.width = px(0.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let middle = |height: Pixels| bounds.top() + (bounds.size.height - height) / 2.;
        let content = size(AvailableSpace::MinContent, AvailableSpace::MinContent);
        let controls = self.controls.layout_as_root(content, window, cx);
        let room = self.controls_room.max(controls.width);
        let width = (bounds.size.width - room - ThemeSpace::GROUP).clamp(px(0.), SEARCH_WIDTH);
        let direction = self.direction;
        let controls_left = direction.left_from_trailing(bounds, px(0.), controls.width);
        let field_inset = controls.width + ThemeSpace::GROUP;
        let field = Bounds::new(
            point(direction.left_from_trailing(bounds, field_inset, width), middle(SEARCH_HEIGHT)),
            size(width, SEARCH_HEIGHT),
        );
        let drag_width = (bounds.size.width - field_inset - width).max(px(0.));
        let drag_left = direction.left_from_trailing(bounds, field_inset + width, drag_width);
        let drag = size(drag_width, bounds.size.height).map(AvailableSpace::Definite);
        self.drag.prepaint_as_root(point(drag_left, bounds.top()), drag, window, cx);
        // A screen reader reads the parts in the order they are prepainted.
        let search = self.search.take().map(|view| {
            let style = StyleRefinement::default().w(field.size.width).h(field.size.height);
            let mut search = view.cached(style).into_any_element();
            let available = field.size.map(AvailableSpace::Definite);
            search.prepaint_as_root(field.origin, available, window, cx);
            search
        });
        self.search_place.set(Some(SearchFieldPlace {
            direction,
            trailing_inset: direction.trailing_inset(field, viewport(window)),
            top: field.top(),
            width: field.size.width,
            height: field.size.height,
            bar_bottom: bounds.bottom(),
        }));
        self.controls.prepaint_at(point(controls_left, middle(controls.height)), window, cx);
        search
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        search: &mut Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.drag.paint(window, cx);
        if let Some(search) = search {
            search.paint(window, cx);
        }
        self.controls.paint(window, cx);
    }
}
