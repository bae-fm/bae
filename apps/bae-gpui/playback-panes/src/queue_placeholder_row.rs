//! The row that stands for a queue entry or a play that has not arrived.

use bae_gpui_album_tracks::GpuiTrackRow;
use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeRadius, ThemeSpace},
};
use bae_gpui_components::GpuiPlaceholderLine;
use gpui::{div, prelude::FluentBuilder, px, size, Div, ParentElement, Pixels, Styled};

/// A still row in the shape of a listed track: its cover and two lines of text.
pub struct GpuiQueuePlaceholderRow {
    pub theme: GpuiTheme,
}

impl GpuiQueuePlaceholderRow {
    pub fn element(self, strings: &Strings) -> Div {
        let theme = self.theme;
        let bar = move |width: Pixels, height: Pixels, radius: Pixels| {
            GpuiPlaceholderLine { size: size(width, height), radius }.element(theme)
        };
        let cover = GpuiTrackRow::COVER_SIZE;
        let direction = TextDirection::translated(strings);
        let lines = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE + ThemeSpace::HAIRLINE)
            .when(direction.is_rtl(), |lines| lines.items_end())
            .child(bar(px(140.), px(12.), ThemeRadius::BAR))
            .child(bar(px(90.), px(10.), ThemeRadius::BAR));
        direction
            .row(div())
            .w_full()
            .h(GpuiTrackRow::LISTED_HEIGHT)
            .items_center()
            .gap(GpuiTrackRow::GAP)
            .px(GpuiTrackRow::INSET)
            .child(bar(cover, cover, ThemeRadius::ARTWORK))
            .child(lines)
    }
}
