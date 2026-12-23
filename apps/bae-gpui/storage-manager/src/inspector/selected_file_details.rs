use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::StorageInspector;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{div, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled, Window};

use super::StorageInspectorServices;
use crate::GpuiFileDetails;

/// The details of the selected file, under the inspector's list, once its read has answered.
pub(super) struct SelectedFileDetails {
    inspector: Entity<StorageInspector>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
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
        div().w_full().children(details)
    }
}
