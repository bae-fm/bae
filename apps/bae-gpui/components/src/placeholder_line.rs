use bae_gpui_bae_kit::theme::GpuiTheme;
use gpui::{div, IntoElement, Pixels, Size, Styled};

/// Draw a still placeholder at the dimensions of the content it replaces.
pub struct GpuiPlaceholderLine {
    pub size: Size<Pixels>,
    pub radius: Pixels,
}

impl GpuiPlaceholderLine {
    pub fn element(self, theme: GpuiTheme) -> impl IntoElement {
        div()
            .w(self.size.width)
            .h(self.size.height)
            .flex_shrink_0()
            .rounded(self.radius)
            .bg(theme.surfaces().missing_art)
    }
}
