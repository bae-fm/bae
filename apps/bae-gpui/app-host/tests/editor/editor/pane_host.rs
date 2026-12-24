//! The window a folder's pane is tested in, found or skipped.

use bae_gpui_bae_kit::BridgeFileVersion;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use gpui::{
    div, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled, Subscription,
    Window,
};

/// The pane under the window's presentations.
pub(super) struct PaneHost<Pane> {
    pub(super) pane: Entity<Pane>,
    pub(super) stack: Entity<Presentations>,
    pub(super) root: FocusHandle,
    /// What the pane's services follow while the window lives.
    pub(super) _following: Vec<Subscription>,
}

impl<Pane: Render> Render for PaneHost<Pane> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.pane.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// The folder's one picture file.
pub(super) fn picture_of(key: &[u8]) -> BridgeFileVersion {
    BridgeFileVersion { path: key.to_vec(), size: 1, modified_at_ns: 0 }
}
