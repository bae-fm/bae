//! An element drawn away from where its layout puts it.

use gpui::{
    point, px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window,
};

/// How far down an element of this height is drawn.
type Down = Box<dyn Fn(Pixels, &Window) -> Pixels>;

/// An element drawn below the place its layout gives it, or above it for a
/// negative distance. The layout stays as it was.
pub struct MovedDown {
    element: AnyElement,
    down: Down,
}

impl MovedDown {
    /// `element` drawn down by what `down` answers for its height, asked each
    /// time the element is placed.
    pub fn new(
        element: impl IntoElement,
        down: impl Fn(Pixels, &Window) -> Pixels + 'static,
    ) -> Self {
        Self { element: element.into_any_element(), down: Box::new(down) }
    }
}

impl Element for MovedDown {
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
        (self.element.request_layout(window, cx), ())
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
        let down = (self.down)(bounds.size.height, window);
        window.with_element_offset(point(px(0.), down), |window| {
            self.element.prepaint(window, cx);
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
        self.element.paint(window, cx);
    }
}
