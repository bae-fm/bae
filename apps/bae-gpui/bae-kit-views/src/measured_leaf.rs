//! A view cached at a size its container measured.

use gpui::{
    AnyElement, AnyView, Entity, IntoElement, Pixels, Render, Size, StyleRefinement, Styled,
};

/// `view` as a leaf of `size`, which GPUI draws again only when the view changes.
pub fn leaf<View: Render>(view: Entity<View>, size: Size<Pixels>) -> AnyElement {
    let room = StyleRefinement::default().flex_none().max_w_full().w(size.width).h(size.height);
    AnyView::from(view).cached(room).into_any_element()
}
