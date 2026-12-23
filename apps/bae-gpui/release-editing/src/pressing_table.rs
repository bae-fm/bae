//! The found pressings as one table.

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{div, AnyElement, App, InteractiveElement, IntoElement, ParentElement, Styled};

use crate::{pressing_columns::PressingCells, IdentifierColumn, PressingColumns};

/// The albums on one grid: every row of every album shares the columns, and the identifier
/// kinds' names head their columns once, above the first album.
pub struct GpuiPressingTable<'a> {
    pub columns: &'a PressingColumns,
    pub theme: GpuiTheme,
}

impl GpuiPressingTable<'_> {
    /// `albums` are [`crate::GpuiReleaseGroup`]s laid out on the table's columns.
    pub fn element(
        self,
        albums: impl IntoIterator<Item = AnyElement>,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let names = (!self.columns.kinds.is_empty()).then(|| {
            let kinds = self
                .columns
                .kinds
                .iter()
                .map(|&(kind, _)| {
                    Some(
                        GpuiThemeTextStyle::DETAIL
                            .styled_div(true)
                            .text_color(self.theme.color(GpuiThemeColor::TEXT_TERTIARY))
                            .child(shot_text(kind.title(strings), cx))
                            .into_any_element(),
                    )
                })
                .collect();
            self.columns.line(PressingCells { kinds, ..Default::default() }, direction)
        });
        let albums = div().w_full().flex().flex_col().gap(ThemeSpace::SECTION).children(albums);
        div()
            .debug_selector(|| "pressing-table".into())
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .children(names)
            .child(albums)
            .into_any_element()
    }
}
