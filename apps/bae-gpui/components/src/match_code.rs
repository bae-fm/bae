use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::GpuiSpinner;
use gpui::{div, prelude::FluentBuilder, Div, ParentElement, SharedString, Styled};

use crate::SelectableText;

/// The six digits two devices both show while one lets the other in, large and
/// centered, for the person to read aloud and check that they match.
pub struct GpuiMatchCode {
    pub code: SharedString,
    /// Inside a sheet, which sets the code a little further from the words
    /// above it.
    pub dialog: bool,
    /// The line under the digits that says what this device waits for.
    pub waiting: Option<SharedString>,
}

impl GpuiMatchCode {
    pub fn element(self, theme: GpuiTheme) -> Div {
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::EDGE)
            .when(self.dialog, |code| code.pt(ThemeSpace::RELATED))
            .child(
                GpuiThemeTextStyle::FIGURE
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(SelectableText {
                        id: "match-code".into(),
                        text: self.code,
                        cut: None,
                        single_line: true,
                        theme,
                    }),
            )
            .children(self.waiting.map(|waiting| GpuiSpinner::new(waiting, theme)))
    }
}
