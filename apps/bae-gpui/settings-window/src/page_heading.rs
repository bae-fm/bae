//! The heading of a Settings pane.

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, WindowAction};
use bae_gpui_components::GpuiBackButton;
use gpui::{AnyElement, App, FocusHandle, IntoElement, ParentElement, SharedString, Styled};

/// Where a page inside a pane goes back to.
pub struct PageBack {
    /// The name of the page it goes back to, which the button says.
    pub destination: SharedString,
    pub focus: FocusHandle,
    pub back: WindowAction,
}

/// A pane's title, with the back button before it on a page inside a pane.
pub struct GpuiPageHeading {
    pub title: SharedString,
    pub back: Option<PageBack>,
}

impl GpuiPageHeading {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let style = GpuiThemeTextStyle::HEADING;
        let back = self.back.map(|PageBack { destination, focus, back }| {
            GpuiBackButton::element(
                "settings-back",
                Some(&destination),
                &focus,
                theme,
                strings,
                move |window, cx| back(window, cx),
                cx,
            )
        });
        direction
            .row(style.styled_div(true))
            .font(style.font_for(strings.locales().translation()))
            .flex_none()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .mb(ThemeSpace::EDGE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(back)
            .child(shown_text(self.title, cx))
            .into_any_element()
    }
}
