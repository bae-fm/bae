use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, IntoElement, ParentElement, Pixels, SharedString,
    Size, Styled,
};

use crate::{control::symbol, shot_elements::labelled_image};

pub struct StatusGlyph {
    pub tone: StatusTone,
    pub icon: GpuiThemeIcon,
    pub frame: Option<Size<Pixels>>,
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
        let path = Self::symbol_path(self.tone)?;
        let color = match self.tone {
            StatusTone::Neutral | StatusTone::Accent => return None,
            StatusTone::Info => theme.accent(),
            StatusTone::Success => theme.color(GpuiThemeColor::SUCCESS_ICON),
            StatusTone::Warning => theme.color(GpuiThemeColor::WARNING_ICON),
            StatusTone::Danger => theme.color(GpuiThemeColor::DANGER_ICON),
        };
        let color = if self.muted { theme.color(GpuiThemeColor::TEXT_SECONDARY) } else { color };
        let graphic = div()
            .flex()
            .items_center()
            .justify_center()
            .when_some(self.frame, |frame, dimensions| {
                frame.w(dimensions.width).h(dimensions.height)
            })
            .child(symbol(path, self.icon.circle_symbol_size(), color));
        Some(match self.label {
            Some(label) => labelled_image("status-glyph", label, graphic, cx),
            None => graphic.into_any_element(),
        })
    }
}
