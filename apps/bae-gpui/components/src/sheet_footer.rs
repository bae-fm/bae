use bae_gpui_bae_kit::theme::ThemeSpace;
use gpui::{div, AnyElement, App, IntoElement, ParentElement, RenderOnce, Styled, Window};

/// A sheet's trailing actions and actions beside the task, such as New folder.
#[derive(IntoElement)]
pub struct GpuiSheetFooter {
    pub leading: Vec<AnyElement>,
    pub trailing: Vec<AnyElement>,
}

impl RenderOnce for GpuiSheetFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .mt(ThemeSpace::INLINE)
            .flex()
            .items_center()
            .justify_between()
            .gap(ThemeSpace::RELATED)
            .child(div().flex().gap(ThemeSpace::RELATED).children(self.leading))
            .child(div().flex().gap(ThemeSpace::RELATED).children(self.trailing))
    }
}
