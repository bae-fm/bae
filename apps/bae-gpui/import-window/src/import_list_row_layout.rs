//! The frame of a Found or Skipped row and the lines its text column can hold.

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::control::symbol;
use bae_gpui_components::{cut_words, LineCut};
use bae_gpui_release_editing::{
    one_line, GpuiImportReleaseSummary, ImportReleaseSummary, ImportReleaseSummaryStyle,
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ElementId, IntoElement, ParentElement,
    Pixels, SharedString, Styled,
};

/// Where a member row's rail runs, from the list's edge: under the header's chevron.
const RAIL_INSET: Pixels = px(16.);

/// The frame a Found or Skipped row draws in: the cover, or its placeholder so that every row's
/// text lines up, then the row's text, then its trailing column. Selection and hover leave its
/// height alone.
pub(crate) struct ImportListRowLayout {
    pub(crate) cover: AnyElement,
    pub(crate) meta: AnyElement,
    /// The column at the end. It keeps its place, and the space before it, when empty.
    pub(crate) trailing: Option<AnyElement>,
    /// A member of a folder group sits under its header, with a rail beside it.
    pub(crate) grouped: bool,
}

impl ImportListRowLayout {
    pub(crate) fn element(self, theme: GpuiTheme, direction: TextDirection) -> Div {
        let Self { cover, meta, trailing, grouped } = self;
        let edge = ThemeSpace::GROUP;
        let leading = if grouped { ThemeSpace::SECTION + ThemeSpace::COMPACT } else { edge };
        let line = direction
            .row(div())
            .relative()
            .size_full()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .py(ThemeSpace::COMPACT)
            .child(div().flex_none().child(cover))
            .child(div().flex_1().min_w_0().child(meta))
            .child(div().flex_none().children(trailing));
        let line = direction.pad(line, leading, edge);
        if !grouped {
            return line;
        }
        let rail =
            div().absolute().top_0().bottom_0().w(px(1.)).bg(theme.color(GpuiThemeColor::HAIRLINE));
        line.child(if direction.is_rtl() { rail.right(RAIL_INSET) } else { rail.left(RAIL_INSET) })
    }
}

/// A row that names its folder, as the main pane's heading does: one with no release read for it
/// yet.
pub struct ImportFolderNameLine {
    pub folder_name: SharedString,
    pub theme: GpuiTheme,
}

impl ImportFolderNameLine {
    pub fn element(self, direction: TextDirection, cx: &App) -> Div {
        let side = GpuiThemeIcon::MEDIUM.symbol_size();
        let glyph = div().flex().flex_none().justify_center().w(side).child(symbol(
            "folder.svg",
            side,
            self.theme.color(GpuiThemeColor::TEXT_SECONDARY),
        ));
        direction
            .row(div())
            .w_full()
            .min_w_0()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .child(glyph)
            .child(cut_words(
                self.folder_name,
                LineCut::FileName,
                self.theme,
                GpuiThemeColor::TEXT_PRIMARY,
                cx,
            ))
    }
}

/// The text column of an import list row: the release's title and artist, or its folder's name
/// while bae has read no release for it, then the lines about it.
pub(crate) struct ImportListRowText {
    /// The id of the release's summary.
    pub(crate) id: ElementId,
    /// The release, and what follows its title.
    pub(crate) release: Option<(ImportReleaseSummary, Option<AnyElement>)>,
    pub(crate) folder_name: SharedString,
    pub(crate) lines: Vec<AnyElement>,
    pub(crate) theme: GpuiTheme,
}

impl ImportListRowText {
    pub(crate) fn element(self, strings: &Strings, cx: &App) -> AnyElement {
        let Self { id, release, folder_name, lines, theme } = self;
        let direction = TextDirection::translated(strings);
        let heading = match release {
            Some((summary, title_accessory)) => GpuiImportReleaseSummary {
                id,
                summary,
                style: ImportReleaseSummaryStyle::Sidebar,
                title_accessory,
                theme,
            }
            .element(strings, cx),
            None => ImportFolderNameLine { folder_name, theme }
                .element(direction, cx)
                .into_any_element(),
        };
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .when(direction.is_rtl(), |column| column.text_right())
            .child(heading)
            .children(lines)
            .into_any_element()
    }
}

/// A line of words about a row, under its title and artist.
pub(crate) fn import_row_state_line(text: SharedString, theme: GpuiTheme, cx: &App) -> AnyElement {
    one_line(GpuiThemeTextStyle::DETAIL, text, cx)
        .w_full()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .into_any_element()
}
