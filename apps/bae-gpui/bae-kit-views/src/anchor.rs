//! Where a control was last painted, for what opens beside it.

use std::{cell::Cell, rc::Rc};

use gpui::{canvas, Bounds, IntoElement, Pixels, Styled};

#[derive(Clone, Default)]
pub struct AnchorBounds(Rc<Cell<Bounds<Pixels>>>);

impl AnchorBounds {
    /// An element that records the bounds of the box it fills. The box holds
    /// the control.
    pub fn record(&self) -> impl IntoElement {
        let bounds = self.0.clone();
        canvas(move |painted, _, _| bounds.set(painted), |_, _, _, _| ()).absolute().inset_0()
    }

    pub fn get(&self) -> Bounds<Pixels> {
        self.0.get()
    }
}
