//! What History shows with no plays: the Mac's `HistoryEmpty`.

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_components::{GpuiContentUnavailable, GpuiInlineMenu};
use gpui::{AnyElement, App, IntoElement, SharedString};

/// The line that says nobody's plays are here, over the choice of whose.
pub struct GpuiHistoryEmpty {
    pub title: SharedString,
    pub menu: GpuiInlineMenu,
}

impl GpuiHistoryEmpty {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let actions = vec![self.menu.into_any_element()];
        GpuiContentUnavailable { title: self.title, description: None, actions }
            .element(theme, cx)
            .into_any_element()
    }
}
