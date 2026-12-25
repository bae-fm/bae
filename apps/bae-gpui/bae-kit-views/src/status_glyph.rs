use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, SharedString, Styled};

use crate::{control::symbol, shot_elements::described_image};

pub struct StatusGlyph {
    pub tone: StatusTone,
    pub icon: GpuiThemeIcon,
    pub muted: bool,
    pub label: Option<SharedString>,
}

impl StatusGlyph {
    /// The symbol a tone draws; the neutral and accent tones draw none.
    pub(crate) fn symbol_path(tone: StatusTone) -> Option<&'static str> {
        match tone {
            StatusTone::Neutral | StatusTone::Accent => None,
            StatusTone::Info => Some("info.svg"),
            StatusTone::Success => Some("check_circle.svg"),
            StatusTone::Warning | StatusTone::Danger => Some("error.svg"),
        }
    }

    pub fn element(self, theme: GpuiTheme, cx: &App) -> Option<AnyElement> {
        self.image(None, theme, cx)
    }

    /// The [`element`](Self::element) of a glyph with a label whose help tag says `description`,
    /// which a screen reader reads after that label.
    pub fn described_element(
        self,
        description: SharedString,
        theme: GpuiTheme,
        cx: &App,
    ) -> Option<AnyElement> {
        self.image(Some(description), theme, cx)
    }

    fn image(
        self,
        description: Option<SharedString>,
        theme: GpuiTheme,
        cx: &App,
    ) -> Option<AnyElement> {
        let path = Self::symbol_path(self.tone)?;
        let color = match self.tone {
            StatusTone::Neutral | StatusTone::Accent => return None,
            StatusTone::Info => theme.accent(),
            StatusTone::Success => theme.color(GpuiThemeColor::SUCCESS_ICON),
            StatusTone::Warning => theme.color(GpuiThemeColor::WARNING_ICON),
            StatusTone::Danger => theme.color(GpuiThemeColor::DANGER_ICON),
        };
        let color = if self.muted { theme.color(GpuiThemeColor::TEXT_SECONDARY) } else { color };
        let graphic = div().flex().items_center().justify_center().child(symbol(
            path,
            self.icon.circle_symbol_size(),
            color,
        ));
        Some(match self.label {
            Some(label) => described_image("status-glyph", label, description, graphic, cx),
            None => graphic.into_any_element(),
        })
    }
}
