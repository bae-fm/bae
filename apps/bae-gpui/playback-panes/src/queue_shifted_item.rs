//! An item of the queue's table, drawn away from where the list laid it out
//! while a removed row's place closes.

use std::{cell::Cell, rc::Rc};

use gpui::{
    point, px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    LayoutId, Pixels, Window,
};

/// How far the rows are from where the list laid them out, while a removed row's
/// place closes.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct RowsShift {
    /// The removed row's item.
    pub(crate) index: usize,
    /// How far down the items from `index` on are.
    pub(crate) from_index: Pixels,
    /// How far up the items before `index` are.
    pub(crate) before_index: Pixels,
}

/// An item's content, moved by the shift as it is placed. The list lays out for
/// where the motion ends, and no view reads how far the motion is.
pub(crate) struct ShiftedItem {
    pub(crate) index: usize,
    pub(crate) shift: Rc<Cell<RowsShift>>,
    pub(crate) child: AnyElement,
}

impl Element for ShiftedItem {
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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let shift = self.shift.get();
        let offset = if self.index >= shift.index { shift.from_index } else { -shift.before_index };
        window.with_element_offset(point(px(0.), offset), |window| {
            self.child.prepaint(window, cx);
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
        self.child.paint(window, cx);
    }
}
