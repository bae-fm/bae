use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, GpuiEyebrow};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, ParentElement, SharedString, Styled,
};

/// The album page's tracks by side or disc: each group's heading, its tracks in
/// two columns of one width, and its playing time.
pub struct GpuiTrackColumns {
    pub groups: Vec<TrackColumnsGroup>,
}

/// One side or disc.
pub struct TrackColumnsGroup {
    pub heading: Option<SharedString>,
    /// One column or two; a side of one column leaves the second empty.
    pub columns: Vec<AnyElement>,
    pub total: Option<SharedString>,
}

impl GpuiTrackColumns {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> Div {
        let groups = self.groups.into_iter().enumerate().map(|(index, group)| {
            let TrackColumnsGroup { heading, columns, total } = group;
            let heading = heading.map(|heading| {
                GpuiEyebrow(heading)
                    .element(theme, cx)
                    .when(index > 0, |heading| heading.pt(ThemeSpace::EDGE))
                    .pb(ThemeSpace::COMPACT)
            });
            let mut columns = columns.into_iter();
            let slots = [columns.next(), columns.next()]
                .map(|column| div().flex_1().min_w_0().flex().flex_col().children(column));
            let total = total.map(|total| {
                GpuiThemeTextStyle::FINE
                    .styled_div(true)
                    .pt(ThemeSpace::RELATED)
                    .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                    .child(shown_text(total, cx))
            });
            div()
                .flex()
                .flex_col()
                .children(heading)
                .child(div().flex().items_start().gap(ThemeSpace::PAGE).children(slots))
                .children(total)
        });
        div().flex().flex_col().w_full().children(groups)
    }
}
