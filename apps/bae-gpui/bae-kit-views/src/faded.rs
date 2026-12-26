//! An element painted as opaque as a value says that no view reads.

use gpui::{
    div, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, Styled, Window,
};

/// An element painted `opacity` opaque.
pub struct Faded {
    element: Option<AnyElement>,
    opacity: Box<dyn Fn() -> f32>,
}

impl Faded {
    /// `element` painted as opaque as `opacity` answers, asked each time the
    /// element is laid out.
    pub fn new(element: impl IntoElement, opacity: impl Fn() -> f32 + 'static) -> Self {
        Self { element: Some(element.into_any_element()), opacity: Box::new(opacity) }
    }
}

impl Element for Faded {
    type RequestLayoutState = AnyElement;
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
    ) -> (LayoutId, AnyElement) {
        let element = self.element.take().expect("an element is laid out once");
        let mut faded = div().opacity((self.opacity)()).child(element).into_any_element();
        (faded.request_layout(window, cx), faded)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        faded: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        faded.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        faded: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        faded.paint(window, cx);
    }
}
