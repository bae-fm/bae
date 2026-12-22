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
    pub fn element(self, theme: GpuiTheme, cx: &App) -> Option<AnyElement> {
        let (path, color) = match self.tone {
            StatusTone::Neutral | StatusTone::Accent => return None,
            StatusTone::Info => ("info.svg", theme.accent()),
            StatusTone::Success => ("check_circle.svg", theme.color(GpuiThemeColor::SUCCESS_ICON)),
            StatusTone::Warning => ("error.svg", theme.color(GpuiThemeColor::WARNING_ICON)),
            StatusTone::Danger => ("error.svg", theme.color(GpuiThemeColor::DANGER_ICON)),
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
