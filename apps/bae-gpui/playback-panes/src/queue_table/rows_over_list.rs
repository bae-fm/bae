//! The queue's list with the rows that move or fade over it.

use gpui::{
    point, px, size, AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, Size, Window,
};

/// What the table does before its list lays out, given the view's size and
/// whether the last frame drew the table.
type Before = Box<dyn FnMut(Size<Pixels>, bool, &mut Window, &mut App)>;
/// The rows to draw over the laid-out list, each with how far down the view it
/// goes, given the view's size.
type After = Box<dyn FnMut(Bounds<Pixels>, &mut Window, &mut App) -> Vec<(Pixels, AnyElement)>>;

/// The list, and over it, clipped to it, pictures of rows, which take no
/// pointer and no focus and which a screen reader skips.
pub(super) struct RowsOverList {
    pub(super) list: AnyElement,
    pub(super) before: Before,
    pub(super) after: After,
}

impl Element for RowsOverList {
    type RequestLayoutState = ();
    type PrepaintState = Vec<(Pixels, AnyElement)>;

    fn id(&self) -> Option<ElementId> {
        Some("queue-rows".into())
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
        (self.list.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        // GPUI keeps an element's state from one frame to the next, and drops it
        // after a frame that did not draw the element.
        let id = id.expect("the element has an id");
        let drawn_before =
            window.with_element_state(id, |state: Option<()>, _| (state.is_some(), ()));
        (self.before)(bounds.size, drawn_before, window, cx);
        self.list.prepaint(window, cx);
        let mut rows = (self.after)(bounds, window, cx);
        let available =
            size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::MinContent);
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            window.inert(|window| {
                for (down, row) in &mut rows {
                    row.layout_as_root(available, window, cx);
                    row.prepaint_at(bounds.origin + point(px(0.), *down), window, cx);
                }
            });
        });
        rows
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        rows: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.list.paint(window, cx);
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            window.inert(|window| {
                for (_, row) in rows {
                    row.paint(window, cx);
                }
            });
        });
    }
}
