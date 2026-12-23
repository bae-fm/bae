use bae_gpui_bae_kit::text_direction::TextDirection;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, IntoElement, ParentElement, Pixels, Styled,
};

use crate::library_page::WIDEST_COLUMN;

/// The artists and composers views: the list at a fixed width on the window's background and,
/// beside it with no rule between them, the card of the picked person. The two stand in the
/// Library's column, which is capped unless the Library takes the window's full width.
#[derive(Clone, Copy)]
pub(crate) struct GpuiBrowseSplit {
    pub(crate) full_width: bool,
    pub(crate) direction: TextDirection,
}

impl GpuiBrowseSplit {
    const LIST_WIDTH: Pixels = px(320.);

    pub(crate) fn element(self, list: impl IntoElement, detail: impl IntoElement) -> AnyElement {
        let panes = self
            .direction
            .row(div())
            .w_full()
            .h_full()
            .when(!self.full_width, |panes| panes.max_w(WIDEST_COLUMN))
            .child(div().flex_none().w(Self::LIST_WIDTH).h_full().child(list))
            .child(div().flex_1().min_w_0().h_full().child(detail));
        div().size_full().min_h_0().flex().justify_center().child(panes).into_any_element()
    }
}
