use bae_gpui_bae_kit::theme::{GpuiTheme, ThemeSpace};
use bae_gpui_bae_kit_views::{GpuiRow, GpuiSection};
use bae_gpui_components::BoxRow;
use gpui::{
    div, AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled,
};

/// A pane's sections, one under another. Each pane scrolls by itself, from its
/// own top, so `id` names its pane.
pub(crate) fn pane_column(
    id: impl Into<ElementId>,
    sections: Vec<GpuiSection>,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(ThemeSpace::GROUP + ThemeSpace::LINE)
        .children(sections.into_iter().map(|section| section.element(theme, cx).flex_none()))
        .into_any_element()
}

/// A settings box's row of one label with its control, or with none yet.
pub(crate) fn control_row(label: SharedString, control: Option<AnyElement>) -> BoxRow {
    let mut row = GpuiRow::new(label);
    row.controls.extend(control);
    BoxRow::Row(Box::new(row))
}
