use bae_gpui_bae_kit::theme::{GpuiTheme, ThemeSpace};
use gpui::{div, px, Div, Styled};

/// The line in the accent where a dragged row will drop, over the gap between
/// two rows. It takes no room, so no row moves, and it answers no input.
pub struct GpuiQueueInsertLine;

impl GpuiQueueInsertLine {
    pub fn element(theme: GpuiTheme) -> Div {
        div().h(px(2.)).my(-ThemeSpace::HAIRLINE).mx(ThemeSpace::RELATED).bg(theme.accent())
    }
}
