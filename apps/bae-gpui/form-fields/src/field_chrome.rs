use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, ThemeRadius, ThemeSize, ThemeSpace};
use gpui::{point, prelude::FluentBuilder, px, BoxShadow, Div, InteractiveElement, Rgba, Styled};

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
                    .when(invalid || focused, |view| {
                        let color = if invalid {
                            danger.opacity(0.35)
                        } else {
                            theme.accent().opacity(0.45)
                        };
                        view.shadow(vec![field_halo(color)])
                    })
            }
        }
    }
}

pub(crate) fn field_halo(color: Rgba) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(3.),
        inset: false,
    }
}
