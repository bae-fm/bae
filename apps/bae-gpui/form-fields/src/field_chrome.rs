use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, ThemeRadius, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_views::ring::focus_color;
use gpui::{prelude::FluentBuilder, px, Div, InteractiveElement, Rgba, Styled};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FieldChrome {
    #[default]
    Boxed,
    Multiline,
    Inline,
    Bare,
    /// The words of a search or filter field, whose parent draws the box.
    Search,
    /// A field on a value's inset, boxed with the inset's padding, which its
    /// parent colours.
    Inset,
}

impl FieldChrome {
    /// The room between an inline field's edge and its words, which a column pulls the field
    /// out by to keep the words on its own edge.
    pub const INLINE_PULL: gpui::Pixels = ThemeSpace::COMPACT;

    /// Whether a field without the focus ends a value that is too long for it with an
    /// ellipsis. The others cut it at their edge or wrap it.
    pub(super) fn cuts_long_value(self) -> bool {
        matches!(self, Self::Inline | Self::Search)
    }

    /// The box around a field's words. A control drawn as a field, which opens what edits it,
    /// takes this box too.
    pub fn element(
        self,
        theme: GpuiTheme,
        direction: TextDirection,
        enabled: bool,
        focused: bool,
        invalid: bool,
    ) -> Div {
        let field = gpui::div().flex().items_center();
        match self {
            Self::Bare | Self::Search => field,
            // The trailing padding gives the caret a point of its own.
            Self::Inset => {
                let inset = ThemeSpace::COMPACT - ThemeSpace::HAIRLINE;
                direction.pad(field, inset, inset - px(1.)).py(ThemeSpace::HAIRLINE)
            }
            Self::Inline => {
                let fill = theme.surfaces().field;
                let edge = theme.color(GpuiThemeColor::FIELD_EDGE);
                field
                    .min_h(px(22.))
                    .px(ThemeSpace::COMPACT - px(1.))
                    .py(ThemeSpace::LINE - px(1.))
                    .rounded(ThemeRadius::CHIP)
                    .border_1()
                    .border_color(if focused { edge } else { gpui::rgba(0) })
                    .when(focused, |view| view.bg(fill))
                    .when(enabled, |view| view.hover(move |view| view.bg(fill).border_color(edge)))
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
            Self::Bare | Self::Search | Self::Inline | Self::Inset => None,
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
