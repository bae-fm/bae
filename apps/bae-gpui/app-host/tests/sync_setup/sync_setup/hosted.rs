use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Window,
};

use crate::layer_window::LayerParts;

/// A window's root over one view, as the sheet around the view stands on it.
pub(super) struct Hosted<V: Render> {
    pub view: Entity<V>,
    root: FocusHandle,
    stack: Entity<Presentations>,
}

impl<V: Render> Hosted<V> {
    pub(super) fn new(
        parts: LayerParts,
        window: &mut Window,
        cx: &mut Context<Self>,
        view: impl FnOnce(&LayerParts, &mut Window, &mut Context<V>) -> V,
    ) -> Self {
        let view = cx.new(|cx| view(&parts, window, cx));
        Self { view, root: parts.root, stack: parts.stack }
    }
}

impl<V: Render> Render for Hosted<V> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.view.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}
