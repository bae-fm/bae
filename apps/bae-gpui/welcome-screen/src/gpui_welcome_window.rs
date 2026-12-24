use bae_gpui_bae_kit::{strings::Strings, theme::GpuiTheme};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use gpui::{div, AnyElement, App, Div, IntoElement, ParentElement, Styled};

/// The welcome window around a welcome screen: the window's frame, whose title bar shows no
/// name, with `menu_bar` under it and `content` centred in the rest.
pub struct GpuiWelcomeWindow<'a, C> {
    pub chrome: &'a GpuiWindow,
    pub frame: WindowFrame,
    /// The app's menu bar, which a window with no library host has none of.
    pub menu_bar: Option<AnyElement>,
    pub content: C,
}

impl<C: IntoElement> GpuiWelcomeWindow<'_, C> {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Div {
        let content =
            div().min_h_0().flex_1().flex().items_center().justify_center().child(self.content);
        let body =
            div().min_h_0().flex_1().flex().flex_col().children(self.menu_bar).child(content);
        self.chrome.frame(self.frame, body, theme, strings, cx)
    }
}
