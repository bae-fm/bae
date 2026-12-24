use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, GpuiDivider, GpuiRow, ROW_HEIGHT};
use gpui::{
    div, px, AnyElement, App, Corners, Div, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::GpuiNested;

/// Rows share a surface. An empty message, when supplied, takes its own space.
pub struct GpuiBox {
    pub rows: Vec<BoxRow>,
    pub empty: Option<SharedString>,
}

/// A row accepts controls, text and notices supplied by the caller.
pub enum BoxRow {
    Content(AnyElement),
    Control(AnyElement),
    /// A setting's row, which the box draws, so the row's fill follows the
    /// box's corners. A nested row has no separator above it.
    Row(Box<GpuiRow>),
    /// What belongs to the row above it, with no separator between them.
    Nested(GpuiNested),
    /// What explains the row above it, joined to it with no separator and laid out by the
    /// caller, its padding with it.
    Explanation(AnyElement),
    Notice(AnyElement),
    /// A notice about the row above it, joined to it with no separator.
    JoinedNotice(AnyElement),
}

impl GpuiBox {
    /// The line between two rows, for a caller that draws a run of rows of its own.
    pub fn separator(theme: GpuiTheme, window: &Window) -> Div {
        row_separator(theme, window).px(ThemeSpace::GROUP)
    }

    /// The box's radius at the corners a row shares with it.
    pub fn corners(first: bool, last: bool) -> Corners<gpui::Pixels> {
        let radius = |shared| if shared { ThemeRadius::CARD } else { px(0.) };
        Corners {
            top_left: radius(first),
            top_right: radius(first),
            bottom_right: radius(last),
            bottom_left: radius(last),
        }
    }

    pub fn element(self, theme: GpuiTheme, strings: &Strings, window: &Window, cx: &App) -> Div {
        if self.rows.is_empty() {
            return match self.empty {
                Some(message) => surface(theme)
                    .min_h(px(108.))
                    .items_center()
                    .justify_center()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(
                        div()
                            .id(message.clone())
                            .role(Role::Label)
                            .aria_value(message.clone())
                            .child(shot_text(message, cx)),
                    ),
                None => div(),
            };
        }

        let last = self.rows.len() - 1;
        surface(theme).children(self.rows.into_iter().enumerate().flat_map(|(index, row)| {
            let nested = match &row {
                BoxRow::Row(row) => row.nested,
                BoxRow::Nested(_) | BoxRow::Explanation(_) | BoxRow::JoinedNotice(_) => true,
                BoxRow::Content(_) | BoxRow::Control(_) | BoxRow::Notice(_) => false,
            };
            let separator =
                (index > 0 && !nested).then(|| Self::separator(theme, window).into_any_element());
            let row = match row {
                BoxRow::Content(content) => row_content().child(content).into_any_element(),
                BoxRow::Control(control) | BoxRow::Explanation(control) => control,
                BoxRow::Row(mut row) => {
                    row.corners = Self::corners(index == 0, index == last);
                    row.element(theme, strings, cx)
                }
                BoxRow::Nested(nested) => {
                    nested.element(TextDirection::translated(strings), theme, cx).into_any_element()
                }
                BoxRow::Notice(notice) | BoxRow::JoinedNotice(notice) => div()
                    .px(ThemeSpace::GROUP)
                    .pb(ThemeSpace::GROUP)
                    .child(notice)
                    .into_any_element(),
            };
            [separator, Some(row)].into_iter().flatten()
        }))
    }
}

pub(super) fn row_content() -> Div {
    div()
        .flex()
        .items_center()
        .min_h(ROW_HEIGHT)
        .px(ThemeSpace::GROUP)
        .py(ThemeSpace::RELATED + ThemeSpace::LINE)
}

pub(super) fn row_separator(theme: GpuiTheme, window: &Window) -> Div {
    div().opacity(0.6).child(GpuiDivider::horizontal().element(theme, window))
}

fn surface(theme: GpuiTheme) -> Div {
    GpuiThemeTextStyle::BODY
        .styled_div(true)
        .w_full()
        .flex()
        .flex_col()
        .rounded(ThemeRadius::CARD)
        .bg(theme.surfaces().surface)
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
}
