use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeTextStyle},
};
use bae_gpui_bae_kit_views::GpuiDivider;
use gpui::{div, App, IntoElement, ParentElement, Pixels, Styled, Window};

use crate::{line_width::line_width, GpuiTextField};

pub struct FieldColumn;

impl FieldColumn {
    pub fn element(
        rows: Vec<GpuiTextField>,
        label_width: Option<Pixels>,
        row_spacing: Pixels,
        grouped: bool,
        direction: TextDirection,
        theme: GpuiTheme,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let label_width = label_width.or_else(|| {
            rows.iter()
                .filter_map(|row| row.label.as_ref())
                .map(|label| {
                    line_width(
                        label.clone(),
                        GpuiThemeTextStyle::BODY.font(),
                        GpuiThemeTextStyle::BODY.size,
                        window,
                    )
                })
                .max_by(|a, b| f32::from(*a).total_cmp(&f32::from(*b)))
        });
        let mut column = div().flex().flex_col().gap(row_spacing);
        for (index, row) in rows.into_iter().enumerate() {
            if grouped && index > 0 {
                column = column.child(GpuiDivider::horizontal().element(theme, window));
            }
            column = column.child(row.element(label_width, direction, theme, cx));
        }
        column
    }
}
