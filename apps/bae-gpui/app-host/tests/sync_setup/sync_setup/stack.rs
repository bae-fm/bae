use std::any::Any;

use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use gpui::{div, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled, Window};

use crate::layer_window::LayerParts;

/// A window's root that shows the sheets of its stack and nothing else.
pub(super) struct Stack {
    root: FocusHandle,
    stack: Entity<Presentations>,
    /// What shows on the stack while it lives, such as the window's alert.
    _kept: Option<Box<dyn Any>>,
}

impl Stack {
    pub(super) fn new(parts: LayerParts) -> Self {
        Self { root: parts.root, stack: parts.stack, _kept: None }
    }

    /// [`Self::new`], keeping `presenter`, which shows on the stack while the window is open.
    pub(super) fn keeping(mut self, presenter: impl Any) -> Self {
        self._kept = Some(Box::new(presenter));
        self
    }
}

impl Render for Stack {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div().size_full().relative().child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}
