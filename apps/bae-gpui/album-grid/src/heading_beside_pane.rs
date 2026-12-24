//! The library's heading over a grid beside the side pane.

use std::rc::Rc;

use bae_gpui_bae_kit::BridgeAlbumGridMetrics;
use bae_gpui_components::{SidePaneMotion, SIDE_PANE_WIDTH};
use gpui::{
    point, px, relative, size, AnyElement, App, Bounds, Display, Element, ElementId, FlexDirection,
    GlobalElementId, InspectorElementId, LayoutId, Length, Pixels, Style, Window,
};

/// The heading above a grid that moves its cards on the side pane's clock. The heading lays
/// out at the width the grid has once the pane stops, and keeps its left edge in line with
/// the cards of the first column on each frame on the way there.
pub struct GpuiHeadingBesidePane {
    pub side_pane: Rc<SidePaneMotion>,
    /// Whether the grid takes the view's whole width.
    pub full_width: bool,
    pub heading: AnyElement,
}

impl GpuiHeadingBesidePane {
    /// How far right of its laid out place the heading of a view `width` wide stands.
    fn shift(&self, width: Pixels, cx: &App) -> Pixels {
        let ends = if self.side_pane.is_open() { SIDE_PANE_WIDTH } else { px(0.) };
        let closed = width + ends;
        let left = |width: Pixels| {
            BridgeAlbumGridMetrics::new(f64::from(f32::from(width)), self.full_width).row_left
                as f32
        };
        let taken = self.side_pane.taken(cx.background_executor().now()) / SIDE_PANE_WIDTH;
        let (shut, open) = (left(closed), left(closed - SIDE_PANE_WIDTH));
        px(shut + (open - shut) * taken - left(width))
    }
}

impl Element for GpuiHeadingBesidePane {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
        // As wide as the view, which the heading's row can be narrower than.
        let style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            size: size(relative(1.).into(), Length::Auto),
            ..Default::default()
        };
        let heading = self.heading.request_layout(window, cx);
        (window.request_layout(style, [heading], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let shift = self.shift(bounds.size.width, cx);
        window.with_element_offset(point(shift, px(0.)), |window| {
            self.heading.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.heading.paint(window, cx);
    }
}
