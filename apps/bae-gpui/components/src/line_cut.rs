use bae_gpui_bae_kit::theme::{AppearanceColor, GpuiTheme, GpuiThemeTextStyle};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{App, Div, ParentElement, SharedString, Styled, TextOverflow};

/// Where a one-line label omits text when it runs out of space.
#[derive(Clone, Copy)]
pub enum LineCut {
    FileName,
    Prose,
}

impl LineCut {
    pub fn overflow(self) -> TextOverflow {
        match self {
            Self::FileName => TextOverflow::TruncateMiddle("…".into()),
            Self::Prose => TextOverflow::Truncate("…".into()),
        }
    }
}

/// Monospace words on one line, cut where `cut` says when they run out of room.
pub fn cut_words(
    words: SharedString,
    cut: LineCut,
    theme: GpuiTheme,
    color: AppearanceColor,
    cx: &App,
) -> Div {
    GpuiThemeTextStyle::MONO
        .styled_div(true)
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_overflow(cut.overflow())
        .text_color(theme.color(color))
        .child(shown_text(words, cx))
}
