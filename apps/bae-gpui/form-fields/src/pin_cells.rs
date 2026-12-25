use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace};
use bae_gpui_bae_kit_views::{ring::Ringed, shot_elements::shown_text};
use gpui::{
    div, prelude::FluentBuilder, px, App, Div, LayoutDirection, ParentElement, Pixels, Styled,
    Window,
};

use crate::{field_chrome::ring_color, TextEditor};

pub(super) const CELL_WIDTH: Pixels = px(40.);
pub(super) const CELL_HEIGHT: Pixels = px(48.);
pub(super) const CELL_STEP: Pixels = px(48.);

pub(super) fn element(editor: &TextEditor, cells: usize, window: &Window, cx: &App) -> Div {
    let theme = editor.theme(cx);
    let value = editor.text().as_bytes();
    let error = editor.invalid();
    let danger = theme.color(GpuiThemeColor::DANGER);
    let next = value.len().min(cells - 1);
    // A number reads from left to right in each language, and in a right-to-left translation the
    // boxes stay together at the right edge.
    let row = div().flex().layout_direction(LayoutDirection::LeftToRight).gap(ThemeSpace::RELATED);
    let row = row.when(editor.direction(cx).is_rtl(), Styled::justify_end);
    row.children((0..cells).map(|index| {
        let marked = editor.is_focused(window) && index == next && !error;
        let face = if marked { theme.surfaces().field_hover } else { theme.surfaces().field };
        let cell = GpuiThemeTextStyle::FIGURE
            .styled_div(true)
            .font(GpuiThemeTextStyle::FIGURE.tabular_font())
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .w(CELL_WIDTH)
            .h(CELL_HEIGHT)
            .rounded(ThemeRadius::FIELD)
            .border_1()
            .border_color(if error { danger } else { theme.color(GpuiThemeColor::FIELD_EDGE) })
            .bg(face)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .when_some(value.get(index), |view, byte| {
                view.child(shown_text(char::from(*byte).to_string(), cx))
            });
        Ringed::new(cell, ring_color(theme, marked, error))
    }))
}
