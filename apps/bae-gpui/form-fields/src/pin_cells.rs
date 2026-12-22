use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{div, prelude::FluentBuilder, px, App, Div, ParentElement, Pixels, Styled, Window};

use crate::{field_chrome::field_halo, TextEditor};

pub(super) const CELL_WIDTH: Pixels = px(40.);
pub(super) const CELL_HEIGHT: Pixels = px(48.);
pub(super) const CELL_STEP: Pixels = px(48.);

pub(super) fn element(editor: &TextEditor, cells: usize, window: &Window, cx: &App) -> Div {
    let theme = editor.theme;
    let value = editor.text().as_bytes();
    let error = editor.invalid();
    let danger = theme.color(GpuiThemeColor::DANGER);
    let next = value.len().min(cells - 1);
    div().flex().gap(ThemeSpace::RELATED).children((0..cells).map(|index| {
        let ring = editor.is_focused(window) && index == next && !error;
        let face = if ring { theme.surfaces().field_hover } else { theme.surfaces().field };
        GpuiThemeTextStyle::FIGURE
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
            .when(error || ring, |view| {
                let color = if error { danger.opacity(0.35) } else { theme.accent().opacity(0.45) };
                view.shadow(vec![field_halo(color)])
            })
            .when_some(value.get(index), |view, byte| {
                view.child(shot_text(char::from(*byte).to_string(), cx))
            })
    }))
}
