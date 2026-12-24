//! The side pane's frame: the Mac's `MacSidePane`.

use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiTheme};
use bae_gpui_bae_kit_views::GpuiDivider;
use bae_gpui_components::SIDE_PANE_WIDTH;
use gpui::{div, prelude::FluentBuilder, AnyElement, IntoElement, ParentElement, Styled, Window};

/// The pane docked at the window's end: its head over the tab's content, one surface step above
/// the content beside it, with a hairline on the docked edge.
pub struct GpuiSidePane {
    pub header: AnyElement,
    pub content: AnyElement,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

impl GpuiSidePane {
    pub fn element(self, window: &Window) -> AnyElement {
        let Self { header, content, direction, theme } = self;
        let hairline = div()
            .absolute()
            .top_0()
            .bottom_0()
            .map(|edge| match direction {
                TextDirection::LeftToRight => edge.left_0(),
                TextDirection::RightToLeft => edge.right_0(),
            })
            .child(GpuiDivider::vertical().element(theme, window));
        div()
            .relative()
            .flex_none()
            .w(SIDE_PANE_WIDTH)
            .h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.surfaces().surface)
            .child(header)
            .child(div().flex_1().min_h_0().child(content))
            .child(hairline)
            .into_any_element()
    }
}
