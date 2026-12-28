use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Rgba, SharedString, Styled};

use crate::{control::symbol, shot_elements::described_image};

pub struct StatusGlyph {
    pub tone: StatusTone,
    pub icon: GpuiThemeIcon,
    pub muted: bool,
}

impl StatusGlyph {
    /// The symbol a tone draws and its ink; the neutral and accent tones draw none.
    pub(crate) fn drawn(tone: StatusTone, theme: GpuiTheme) -> Option<(&'static str, Rgba)> {
        let ink = |role| theme.color(role);
        match tone {
            StatusTone::Neutral | StatusTone::Accent => None,
            StatusTone::Info => Some(("info.svg", theme.accent())),
            StatusTone::Success => Some(("check_circle.svg", ink(GpuiThemeColor::SUCCESS_ICON))),
            StatusTone::Warning => Some(("error.svg", ink(GpuiThemeColor::WARNING_ICON))),
            StatusTone::Danger => Some(("error.svg", ink(GpuiThemeColor::DANGER_ICON))),
        }
    }

    /// The glyph, which a screen reader reads as `label`, and skips with none.
    pub fn element(
        self,
        label: Option<SharedString>,
        theme: GpuiTheme,
        cx: &App,
    ) -> Option<AnyElement> {
        self.image(label.map(|label| (label, None)), theme, cx)
    }

    /// The [`element`](Self::element) of a glyph named `label` whose help tag says `description`,
    /// which a screen reader reads after that label.
    pub fn described_element(
        self,
        label: SharedString,
        description: SharedString,
        theme: GpuiTheme,
        cx: &App,
    ) -> Option<AnyElement> {
        self.image(Some((label, Some(description))), theme, cx)
    }

    fn image(
        self,
        name: Option<(SharedString, Option<SharedString>)>,
        theme: GpuiTheme,
        cx: &App,
    ) -> Option<AnyElement> {
        let (path, color) = Self::drawn(self.tone, theme)?;
        let color = if self.muted { theme.color(GpuiThemeColor::TEXT_SECONDARY) } else { color };
        let graphic = div().flex().items_center().justify_center().child(symbol(
            path,
            self.icon.circle_symbol_size(),
            color,
        ));
        Some(match name {
            Some((label, description)) => {
                described_image("status-glyph", label, description, graphic, cx)
            }
            None => graphic.into_any_element(),
        })
    }
}
