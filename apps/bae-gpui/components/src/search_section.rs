use bae_gpui_bae_kit::theme::{GpuiTheme, ThemeSpace};
use bae_gpui_bae_kit_views::GpuiEyebrow;
use gpui::{
    div, App, InteractiveElement, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled,
};

/// The heading of a section of search results, such as Albums or Tracks.
pub struct GpuiSearchSection(pub SharedString);

impl GpuiSearchSection {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> impl IntoElement {
        div()
            .id(self.0.clone())
            .role(Role::Heading)
            .aria_label(self.0.clone())
            .w_full()
            .px(ThemeSpace::RELATED)
            .pt(ThemeSpace::GROUP)
            .pb(ThemeSpace::RELATED)
            .child(GpuiEyebrow(self.0).element(theme, cx))
    }
}
