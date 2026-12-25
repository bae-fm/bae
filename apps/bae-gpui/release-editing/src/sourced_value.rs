//! A fact about a pressing as its records state it.

use std::ops::Range;

use bae_gpui_bae_kit::{
    bridge_words::StatedValue,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor},
};
use bae_gpui_bae_kit_views::shot_elements::shown_painted_text;
use gpui::{AnyElement, App, HighlightStyle, Hsla, IntoElement, SharedString, StyledText};

/// The values the records of a pressing state for one fact, each followed by the catalogs
/// that state it in grey: "1992 MusicBrainz / 1993 Discogs". It takes the type of the text
/// around it.
pub struct GpuiSourcedValue {
    text: SharedString,
    /// The parts of `text` that name catalogs and separate values.
    grey: Vec<Range<usize>>,
}

impl GpuiSourcedValue {
    pub fn new(values: &[StatedValue], strings: &Strings) -> Self {
        let alternatives = text!(strings, Core, "core.pressing.alternatives_separator");
        let mut words = String::new();
        let mut grey = Vec::new();
        for (index, stated) in values.iter().enumerate() {
            if index > 0 {
                let from = words.len();
                words.push_str(&alternatives);
                grey.push(from..words.len());
            }
            words.push_str(&stated.value);
            if !stated.catalogs.is_empty() {
                let from = words.len();
                words.push(' ');
                words.push_str(&stated.catalogs);
                grey.push(from..words.len());
            }
        }
        Self { text: words.into(), grey }
    }

    /// The words the value draws, which a column measures.
    pub fn text(&self) -> &SharedString {
        &self.text
    }

    pub fn element(self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let grey = HighlightStyle {
            color: Some(Hsla::from(theme.color(GpuiThemeColor::TEXT_TERTIARY))),
            ..Default::default()
        };
        let styled = StyledText::new(self.text.clone())
            .with_highlights(self.grey.into_iter().map(|range| (range, grey)));
        shown_painted_text(styled.into_any_element(), self.text, cx)
    }
}
