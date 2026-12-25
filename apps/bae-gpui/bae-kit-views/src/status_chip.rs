use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius,
        ThemeSpace,
    },
};
use gpui::{AnyElement, App, IntoElement, ParentElement, Rgba, SharedString, Styled};

use crate::{control::symbol, shot_elements::shown_text};

pub struct StatusChip {
    pub label: SharedString,
    pub tone: StatusTone,
    pub icon: Option<&'static str>,
    /// Draws the tint over the surface colour, so that a selection behind the
    /// chip does not show through it.
    pub solid: bool,
}

impl StatusChip {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let style = GpuiThemeTextStyle::CHIP;
        let color = text_color(self.tone, theme);
        direction
            .row(style.styled_div(true))
            .font(style.font_for(strings.locales().translation()))
            .items_center()
            .gap(ThemeSpace::INLINE)
            .px(ThemeSpace::COMPACT)
            .py(ThemeSpace::LINE)
            .rounded(ThemeRadius::CHIP)
            .bg(if self.solid {
                theme.surfaces().surface.blend(color.opacity(ThemeOpacity::TINT))
            } else {
                color.opacity(ThemeOpacity::TINT)
            })
            .text_color(color)
            .children(self.icon.map(|icon| symbol(icon, GpuiThemeIcon::CHIP.symbol_size(), color)))
            .child(shown_text(self.label, cx))
            .into_any_element()
    }
}

pub(crate) fn text_color(tone: StatusTone, theme: GpuiTheme) -> Rgba {
    let role = match tone {
        StatusTone::Neutral => GpuiThemeColor::TEXT_SECONDARY,
        StatusTone::Accent | StatusTone::Info => return theme.accent(),
        StatusTone::Success => GpuiThemeColor::SUCCESS,
        StatusTone::Warning => GpuiThemeColor::WARNING,
        StatusTone::Danger => GpuiThemeColor::DANGER,
    };
    theme.color(role)
}
