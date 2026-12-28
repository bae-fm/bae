use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    strings::Strings,
    theme::{GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_services::StorageInspector;
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, FailedReadNotice, GpuiDivider, Presentations,
};
use gpui::{div, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled, Window};

use super::StorageInspectorServices;
use crate::GpuiFileDetails;

/// The details of the selected file, under the inspector's list, once a read has answered, or
/// why that read failed.
pub(super) struct SelectedFileDetails {
    inspector: Entity<StorageInspector>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// Where the *Details* of a failed read open.
    presentations: Entity<Presentations>,
    close: FocusHandle,
}

impl SelectedFileDetails {
    pub(super) fn new(
        inspector: Entity<StorageInspector>,
        services: &StorageInspectorServices,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&inspector, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        Self {
            inspector,
            theme: services.theme.clone(),
            strings: services.strings.clone(),
            presentations: services.presentations.clone(),
            close: cx.focus_handle(),
        }
    }
}

impl Render for SelectedFileDetails {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let details = self.inspector.read(cx).file().cloned().map(|file| {
            let inspector = self.inspector.clone();
            GpuiFileDetails {
                file,
                close_focus: self.close.clone(),
                on_close: Rc::new(move |_, cx| {
                    inspector.update(cx, |inspector, cx| inspector.select_file(None, cx));
                }),
            }
            .element(theme, self.strings.read(cx), window, cx)
        });
        let error = self.inspector.read(cx).file_failure();
        let error = error.and_then(|error| error.display_error(self.strings.read(cx)));
        let failure = error.map(|error| {
            let inspector = self.inspector.clone();
            let notice = FailedReadNotice {
                id: "storage-file-failed",
                error,
                retry: Rc::new(move |_, cx| {
                    inspector.update(cx, |inspector, cx| inspector.retry_file(cx));
                }),
            };
            let notice =
                notice.quiet_element(&self.presentations, &self.strings, theme, window, cx);
            div()
                .w_full()
                .child(GpuiDivider::horizontal().element(theme, window))
                .child(div().p(ThemeSpace::EDGE).child(notice))
        });
        div().w_full().children(details).children(failure)
    }
}
