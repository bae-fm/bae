use bae_gpui_bae_kit::{strings::Strings, theme::GpuiTheme};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use gpui::{div, App, Div, IntoElement, ParentElement, Styled};

/// The welcome window around a welcome screen: the window's frame, whose title bar shows no
/// name, with `content` centred in it.
pub struct GpuiWelcomeWindow<'a, C> {
    pub chrome: &'a GpuiWindow,
    pub frame: WindowFrame,
    pub content: C,
}

impl<C: IntoElement> GpuiWelcomeWindow<'_, C> {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Div {
        let body =
            div().min_h_0().flex_1().flex().items_center().justify_center().child(self.content);
        self.chrome.frame(self.frame, body, None, theme, strings, cx)
    }
}
