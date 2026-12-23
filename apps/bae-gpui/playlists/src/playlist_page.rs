//! A playlist's page in the side pane: the Mac's `MacPlaylistPage`.

use bae_gpui_album_tracks::GpuiTrackRow;
use bae_gpui_bae_kit::theme::ThemeSpace;
use gpui::{
    div, list, prelude::FluentBuilder, px, AnyElement, App, IntoElement, ListState, ParentElement,
    Pixels, Styled, Window,
};

/// The page as one scrolling list, which draws only the rows in view: the head,
/// then the playlist's entries.
pub struct GpuiPlaylistPage {
    /// One item for the head and one for each entry.
    pub list: ListState,
}

impl GpuiPlaylistPage {
    /// The column an entry's number hangs in, left of the picture's edge.
    pub const NUMBER_WIDTH: Pixels = px(20.);

    /// Draw the page, with `head` drawing its first item and `entry` the entry
    /// at each index after it.
    pub fn element(
        self,
        mut head: impl FnMut(&mut Window, &mut App) -> AnyElement + 'static,
        mut entry: impl FnMut(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> AnyElement {
        let count = self.list.item_count();
        list(self.list, move |index, window, cx| {
            let item = match index.checked_sub(1) {
                None => div().pt(ThemeSpace::GROUP).pb(ThemeSpace::SECTION).child(head(window, cx)),
                Some(entry_index) => div().child(entry(entry_index, window, cx)),
            };
            item.px(GpuiTrackRow::hang(Self::NUMBER_WIDTH))
                .when(index + 1 == count, |item| item.pb(ThemeSpace::SECTION))
                .into_any_element()
        })
        .size_full()
        .into_any_element()
    }
}
