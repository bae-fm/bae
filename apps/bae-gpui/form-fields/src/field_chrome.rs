use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, ThemeRadius, ThemeSize, ThemeSpace};
use bae_gpui_bae_kit_views::ring::focus_color;
use gpui::{prelude::FluentBuilder, px, Div, InteractiveElement, Rgba, Styled};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FieldChrome {
    #[default]
    Boxed,
    Multiline,
    Inline,
    Bare,
}

impl FieldChrome {
    pub(super) fn element(self, theme: GpuiTheme, focused: bool, invalid: bool) -> Div {
        let field = gpui::div().flex().items_center();
        match self {
            Self::Bare => field,
            Self::Inline => {
                let hover = theme.color(GpuiThemeColor::HOVER);
                field
                    .min_h(px(22.))
                    .px(ThemeSpace::COMPACT)
                    .py(ThemeSpace::LINE)
                    .rounded(ThemeRadius::CHIP)
                    .border_1()
                    .border_color(if focused { theme.accent() } else { gpui::rgba(0) })
                    .when(focused, |view| view.bg(hover))
                    .hover(move |view| view.bg(hover))
            }
            Self::Boxed | Self::Multiline => {
                let danger = theme.color(GpuiThemeColor::DANGER);
                let hover = theme.surfaces().field_hover;
                field
                    .px(ThemeSpace::FIELD_INSET - px(1.))
                    .when(self == Self::Boxed, |view| view.h(ThemeSize::FIELD))
                    .when(self == Self::Multiline, |view| view.py(ThemeSpace::RELATED - px(1.)))
                    .rounded(ThemeRadius::FIELD)
                    .border_1()
                    .border_color(if invalid {
                        danger
                    } else {
                        theme.color(GpuiThemeColor::FIELD_EDGE)
                    })
                    .bg(if focused { hover } else { theme.surfaces().field })
                    .hover(move |view| view.bg(hover))
            }
        }
    }

    /// The color of the ring around the field. The inline and bare fields
    /// show none.
    pub(super) fn ring(self, theme: GpuiTheme, focused: bool, invalid: bool) -> Option<Rgba> {
        match self {
            Self::Bare | Self::Inline => None,
            Self::Boxed | Self::Multiline => ring_color(theme, focused, invalid),
        }
    }
}

/// The color of the ring around a field or one of its cells: danger on a refused
/// value, the accent on the focused one and none otherwise.
pub(crate) fn ring_color(theme: GpuiTheme, focused: bool, invalid: bool) -> Option<Rgba> {
    if invalid {
        Some(theme.color(GpuiThemeColor::DANGER).opacity(0.35))
    } else {
        focused.then(|| focus_color(theme))
    }
}
