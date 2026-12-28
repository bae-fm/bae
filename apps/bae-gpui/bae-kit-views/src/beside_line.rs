//! A submenu's face beside the line that opened it.

use bae_gpui_bae_kit::theme::ThemeSpace;
use gpui::{
    anchored, point, size, Anchor, AnyElement, App, AvailableSpace, Bounds, Element, ElementId,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Point,
    Position, ScrollHandle, Style, Window,
};

use crate::menu_view::WINDOW_MARGIN;

/// A submenu's face, placed once this frame has laid out the line that opened it. The line can
/// be one that no frame has drawn yet, as when lines arrive above it in the open menu.
///
/// The face that has the line must prepaint before this element does, as a deferred draw of a
/// lower priority does.
pub(crate) struct BesideLine {
    /// The lines of the face the submenu opened from.
    pub(crate) lines: ScrollHandle,
    pub(crate) line: usize,
    pub(crate) rtl: bool,
    pub(crate) face: Option<AnyElement>,
}

impl Element for BesideLine {
    type RequestLayoutState = ();
    type PrepaintState = AnyElement;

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
        let style = Style { position: Position::Absolute, ..Style::default() };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let line = self
            .lines
            .bounds_for_item(self.line)
            .expect("the face a submenu opened from has laid out its line");
        // The submenu's first line is level with its line, and its face covers a few points of
        // the face it opened from.
        let overlap = ThemeSpace::COMPACT - ThemeSpace::INLINE;
        let target = Bounds::new(
            line.origin + self.lines.offset() - point(overlap, ThemeSpace::COMPACT),
            size(line.size.width + overlap * 2., line.size.height),
        );
        let (beside, corner) = if self.rtl {
            (Anchor::TopLeft, Anchor::TopRight)
        } else {
            (Anchor::TopRight, Anchor::TopLeft)
        };
        let mut placed = anchored()
            .snap_to_window_with_margin(WINDOW_MARGIN)
            .attach(target, beside)
            .anchor(corner)
            .child(self.face.take().expect("an element is prepainted once"))
            .into_any_element();
        let room = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        placed.layout_as_root(room, window, cx);
        placed.prepaint_at(Point::default(), window, cx);
        placed
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        placed: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        placed.paint(window, cx);
    }
}
