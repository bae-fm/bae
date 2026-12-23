//! The one column layout that every album and row of a pressing table shares.

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiThemeTextStyle, ThemeSpace},
    BridgeIdentifierKind, BridgePressing,
};
use gpui::{
    div, px, AnyElement, Div, Font, ParentElement, Pixels, SharedString, Styled, TextRun, Window,
};

use crate::{pressing_words::PressingWords, IdentifierColumn};

/// The year column is as wide as an album's cover.
const YEAR_LEAST: Pixels = px(40.);
/// The dot that marks a pressing a kind names.
pub(crate) const DOT: Pixels = px(6.);
/// The width of the label column where the table has room.
const LABEL_ROOMY: Pixels = px(200.);
const DETAILS_LEAST: Pixels = px(100.);
/// The chevron's glyph and a section's space before it, less the row's inset.
const CHEVRON_COLUMN: Pixels = px(27.);
/// The space between a row's box and its text.
pub(crate) const INSET: Pixels = ThemeSpace::RELATED;
pub(crate) const COLUMN_GAP: Pixels = ThemeSpace::EDGE;

/// The widths of a table's columns. Each is as wide as its widest cell among the rows the
/// table shows, and the details take the width the others leave.
pub struct PressingColumns {
    pub(crate) year: Pixels,
    /// The widest label with the space after it.
    label: Pixels,
    catalog: Pixels,
    country: Pixels,
    format: Pixels,
    pub(crate) kinds: Vec<(BridgeIdentifierKind, Pixels)>,
}

/// The cells of one line of the table.
pub(crate) enum PressingCells {
    /// The names that head the identifier columns, one for each of the table's kinds, in
    /// order. The line leaves the other columns empty.
    Names(Vec<AnyElement>),
    /// A pressing's row.
    Pressing {
        facts: PressingFacts,
        /// One for each of the table's kinds, in order, empty where the kind doesn't name
        /// the pressing.
        marks: Vec<Option<AnyElement>>,
    },
}

/// The cells of a pressing's row outside the identifier columns.
pub(crate) struct PressingFacts {
    pub(crate) year: AnyElement,
    pub(crate) label: AnyElement,
    pub(crate) catalog: AnyElement,
    pub(crate) country: AnyElement,
    pub(crate) format: AnyElement,
    pub(crate) details: AnyElement,
    pub(crate) chevron: AnyElement,
}

impl PressingColumns {
    /// Measure the columns for the pressings the table shows, with a column for each kind.
    pub fn measure<'a>(
        kinds: &[BridgeIdentifierKind],
        pressings: impl IntoIterator<Item = &'a BridgePressing>,
        strings: &Strings,
        window: &Window,
    ) -> Self {
        let body = GpuiThemeTextStyle::BODY;
        let strong = GpuiThemeTextStyle::STRONG;
        // A text lays out to the next device pixel, and so does its column.
        let scale = window.scale_factor();
        let width = |text: &SharedString, font: Font, style: &GpuiThemeTextStyle| {
            let run = TextRun { len: text.len(), font, ..TextRun::default() };
            let shaped =
                window.text_system().shape_line(text.clone(), style.size, &[run], None).width();
            px((f32::from(shaped) * scale).ceil() / scale)
        };
        let mut columns = Self {
            year: YEAR_LEAST,
            label: Pixels::ZERO,
            catalog: Pixels::ZERO,
            country: Pixels::ZERO,
            format: Pixels::ZERO,
            kinds: kinds
                .iter()
                .map(|&kind| {
                    let name: SharedString = kind.title(strings).into();
                    let detail = GpuiThemeTextStyle::DETAIL;
                    (kind, width(&name, detail.font(), &detail).max(DOT))
                })
                .collect(),
        };
        for pressing in pressings {
            let words = PressingWords::new(pressing, strings);
            columns.year =
                columns.year.max(width(words.year.text(), strong.tabular_font(), &strong));
            let label = width(&words.label, body.font(), &body) + ThemeSpace::RELATED;
            columns.label = columns.label.max(label);
            columns.catalog = columns.catalog.max(width(words.catalog.text(), body.font(), &body));
            columns.country = columns.country.max(width(words.country.text(), body.font(), &body));
            columns.format = columns.format.max(width(words.format.text(), body.font(), &body));
        }
        columns
    }

    /// Lay one line out on the columns.
    pub(crate) fn line(&self, cells: PressingCells, direction: TextDirection) -> Div {
        let fixed = |width: Pixels| {
            div().w(width).flex_none().overflow_hidden().whitespace_nowrap().text_ellipsis()
        };
        let mut year = fixed(self.year);
        let mut label = direction
            .pad(div(), Pixels::ZERO, ThemeSpace::RELATED)
            .flex_basis(self.label.max(LABEL_ROOMY))
            .flex_grow(0.)
            .flex_shrink(1.)
            .min_w(self.label)
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis();
        let mut catalog = fixed(self.catalog);
        let mut country = fixed(self.country);
        let mut format = fixed(self.format);
        let mut details = direction
            .pad(div(), Pixels::ZERO, ThemeSpace::GROUP)
            .flex_basis(DETAILS_LEAST)
            .flex_grow(1.)
            .flex_shrink(0.)
            .min_w(DETAILS_LEAST)
            .overflow_hidden();
        let mut chevron = direction.row(div()).w(CHEVRON_COLUMN).flex_none().justify_end();
        let marks = match cells {
            PressingCells::Names(names) => names.into_iter().map(Some).collect(),
            PressingCells::Pressing { facts, marks } => {
                year = year.child(facts.year);
                label = label.child(facts.label);
                catalog = catalog.child(facts.catalog);
                country = country.child(facts.country);
                format = format.child(facts.format);
                details = details.child(facts.details);
                chevron = chevron.child(facts.chevron);
                marks
            }
        };
        let mut marks = marks.into_iter();
        let kinds = self.kinds.iter().map(|&(_, width)| {
            direction
                .row(div())
                .w(width)
                .flex_none()
                .justify_center()
                .children(marks.next().flatten())
        });
        direction
            .row(div())
            .w_full()
            .items_center()
            .gap(COLUMN_GAP)
            .px(INSET)
            .child(year)
            .child(label)
            .child(catalog)
            .child(country)
            .child(format)
            .child(details)
            .children(kinds)
            .child(chevron)
    }
}
