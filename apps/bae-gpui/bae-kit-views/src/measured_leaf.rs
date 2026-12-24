//! A view cached at a size its container measured.

use gpui::{
    AnyElement, AnyView, Entity, IntoElement, Pixels, Render, Size, StyleRefinement, Styled, Window,
};

/// `view` as a leaf of `size`, which GPUI draws again only when the view changes.
pub fn leaf<View: Render>(view: Entity<View>, size: Size<Pixels>, window: &Window) -> AnyElement {
    let view = AnyView::from(view);
    // GPUI builds a screen reader's tree from the views it draws in a frame, so a view it
    // reused would leave the tree.
    if window.is_a11y_active() {
        return view.into_any_element();
    }
    let room = StyleRefinement::default().flex_none().max_w_full().w(size.width).h(size.height);
    view.cached(room).into_any_element()
}
