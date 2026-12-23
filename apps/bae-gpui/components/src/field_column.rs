use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeTextStyle},
};
use bae_gpui_bae_kit_views::GpuiDivider;
use gpui::{div, App, IntoElement, ParentElement, Pixels, Styled, TextRun, Window};

use crate::GpuiTextField;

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
            let text_system = window.text_system();
            let style = GpuiThemeTextStyle::BODY;
            rows.iter()
                .filter_map(|row| row.label.as_ref())
                .map(|label| {
                    let run =
                        TextRun { len: label.len(), font: style.font(), ..TextRun::default() };
                    text_system.shape_line(label.clone(), style.size, &[run], None).width().ceil()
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
