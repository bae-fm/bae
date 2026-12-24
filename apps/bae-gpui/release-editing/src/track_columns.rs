//! The track table's five columns, which its headings and each of its rows are laid out on:
//! Source, Track, Title, Artist and Length.

use bae_gpui_bae_kit::{text_direction::TextDirection, theme::ThemeSpace};
use gpui::{
    div, point, px, relative, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Style,
    Styled, Window,
};

/// The widths of the columns that share what Track and Length leave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackColumns {
    pub source: Pixels,
    pub title: Pixels,
    pub artist: Pixels,
}

impl TrackColumns {
    pub const TRACK: Pixels = px(52.);
    pub const LENGTH: Pixels = px(88.);
    pub const SPACING: Pixels = ThemeSpace::RELATED;
    /// Source, Title and Artist, none of which gets narrower than its floor.
    const FLOORS: [f32; 3] = [160., 120., 100.];
    const SHARES: [f32; 3] = [1.2, 1., 1.];

    /// A table narrower than this scrolls sideways.
    pub fn minimum_table_width() -> Pixels {
        px(Self::FLOORS.iter().sum::<f32>()) + Self::rigid()
    }

    /// The columns of a table `table_width` wide. Source, Title and Artist share what the other
    /// two leave in the ratio 1.2 : 1 : 1. A column whose share is under its floor keeps the
    /// floor, and the others share the rest.
    pub fn resolved(table_width: Pixels) -> Self {
        let width = table_width.max(Self::minimum_table_width());
        let mut widths = Self::FLOORS;
        let mut settled = [false; 3];
        let mut free = f32::from(width - Self::rigid());
        loop {
            let open: Vec<usize> = (0..3).filter(|column| !settled[*column]).collect();
            let shares: f32 = open.iter().map(|column| Self::SHARES[*column]).sum();
            let clamped: Vec<usize> = open
                .iter()
                .copied()
                .filter(|&column| free * Self::SHARES[column] / shares < Self::FLOORS[column])
                .collect();
            if clamped.is_empty() {
                // The last column takes what the others leave, so that rounding loses nothing.
                if let Some((&last, others)) = open.split_last() {
                    let mut left = free;
                    for &column in others {
                        widths[column] = free * Self::SHARES[column] / shares;
                        left -= widths[column];
                    }
                    widths[last] = left;
                }
                break;
            }
            for column in clamped {
                settled[column] = true;
                free -= Self::FLOORS[column];
            }
        }
        let [source, title, artist] = widths.map(px);
        Self { source, title, artist }
    }

    /// The columns and gaps that keep their widths.
    fn rigid() -> Pixels {
        Self::TRACK + Self::LENGTH + Self::SPACING * 4.
    }

    /// Each column's width, in the table's order.
    fn all(self) -> [Pixels; 5] {
        [self.source, Self::TRACK, self.title, self.artist, Self::LENGTH]
    }
}

/// One line of the table: a cell in each column, centred in the line's height. The columns come
/// from the line's own width in the layout pass, so the headings' and the rows' cells line up.
pub(crate) struct TrackColumnsLine {
    height: Pixels,
    direction: TextDirection,
    cells: Vec<AnyElement>,
}

impl TrackColumnsLine {
    pub(crate) fn new(height: Pixels, direction: TextDirection, cells: [AnyElement; 5]) -> Self {
        Self { height, direction, cells: cells.into() }
    }
}

impl Element for TrackColumnsLine {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = self.height.into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let rtl = self.direction.is_rtl();
        let widths = TrackColumns::resolved(bounds.size.width).all();
        let cells = std::mem::take(&mut self.cells);
        let mut before = Pixels::ZERO;
        for (cell, width) in cells.into_iter().zip(widths) {
            // A column of its own, so that the cell's content takes the column's width.
            let mut cell = div().w(width).flex().flex_col().child(cell).into_any_element();
            let room = size(AvailableSpace::Definite(width), AvailableSpace::MinContent);
            let height = cell.layout_as_root(room, window, cx).height;
            let left = if rtl { bounds.size.width - before - width } else { before };
            let top = (self.height - height) / 2.;
            cell.prepaint_at(bounds.origin + point(left, top), window, cx);
            self.cells.push(cell);
            before += width + TrackColumns::SPACING;
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for cell in &mut self.cells {
            cell.paint(window, cx);
        }
    }
}
