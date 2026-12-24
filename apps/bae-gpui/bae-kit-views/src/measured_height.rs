//! The height of a view that its parent caches. A cached view takes its height from its parent,
//! so it says what it laid out at and draws again when that changes, as when a title wraps to a
//! second line.

use std::{cell::Cell, rc::Rc};

use gpui::{canvas, AnyElement, AnyView, Context, IntoElement, Pixels, StyleRefinement, Styled};

/// The height a view last laid out at.
#[derive(Clone, Default)]
pub struct MeasuredHeight(Rc<Cell<Option<Pixels>>>);

impl MeasuredHeight {
    /// What measures the view, which the view lays over its content. A new height, the first
    /// one included, draws the view again, so that its parent caches it at that height.
    pub fn measure<V: 'static>(&self, cx: &Context<V>) -> impl IntoElement + Styled {
        self.canvas(true, cx)
    }

    /// Like [`Self::measure`], but the first layout asks for no draw: the parent caches the
    /// view at whatever draw comes next. For a view that [`Self::forget`]s its height at each
    /// of its changes, which would otherwise never stop drawing.
    pub fn measure_for_the_next_draw<V: 'static>(
        &self,
        cx: &Context<V>,
    ) -> impl IntoElement + Styled {
        self.canvas(false, cx)
    }

    /// Lay the view out at the height of its content again, until it has been measured.
    pub fn forget(&self) {
        self.0.set(None);
    }

    fn canvas<V: 'static>(&self, draw_first: bool, cx: &Context<V>) -> impl IntoElement + Styled {
        let (height, view) = (self.0.clone(), cx.entity_id());
        canvas(
            move |bounds, window, cx| {
                let before = height.replace(Some(bounds.size.height));
                if before.map_or(draw_first, |before| before != bounds.size.height) {
                    window.defer(cx, move |_, cx| cx.notify(view));
                }
            },
            |_, _, _, _| {},
        )
    }

    /// `view` at the width `room` gives it, which GPUI draws again only when it changes;
    /// uncached before its first layout.
    pub fn cached<V: Clone + Into<AnyView> + IntoElement>(
        &self,
        view: &V,
        room: StyleRefinement,
    ) -> AnyElement {
        match self.0.get() {
            Some(height) => {
                let view: AnyView = view.clone().into();
                view.cached(room.flex_none().h(height)).into_any_element()
            }
            None => view.clone().into_any_element(),
        }
    }
}
