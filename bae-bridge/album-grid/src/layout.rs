use std::{ops::Range, sync::Arc};

use crate::BridgeAlbumGridWindowGroup;

/// The space between rows and between the cards of a row.
pub const ALBUM_GRID_ROW_GAP: f64 = 32.;
/// The space beside the rows, and between a card and the detail under it.
pub(crate) const SIDE_INSET: f64 = 16.;
/// The space under the last row.
const BOTTOM_PADDING: f64 = 16.;

/// Horizontal destinations at the available width, in logical points.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridMetrics {
    pub row_left: f64,
    pub row_width: f64,
    pub columns: u32,
    pub card_width: f64,
}

/// The columns of a view `width` wide, its scroll bar left out.
#[uniffi::export]
pub fn bridge_album_grid_columns(width: f64, full_width: bool) -> BridgeAlbumGridMetrics {
    BridgeAlbumGridMetrics::new(width, full_width)
}

impl BridgeAlbumGridMetrics {
    pub fn new(width: f64, full_width: bool) -> Self {
        let content_width = if full_width { width } else { width.min(1240.) };
        let row_width = (content_width - 2. * SIDE_INSET).max(0.);
        let columns = (((row_width + ALBUM_GRID_ROW_GAP) / (200. + ALBUM_GRID_ROW_GAP)).floor()
            as usize)
            .max(1);
        Self {
            row_left: (width - content_width) / 2. + SIDE_INSET,
            row_width,
            columns: columns as u32,
            card_width: (row_width - (columns - 1) as f64 * ALBUM_GRID_ROW_GAP) / columns as f64,
        }
    }

    /// The leading edge of the card in `column`.
    pub fn card_left(&self, column: usize) -> f64 {
        self.row_left + column as f64 * (self.card_width + ALBUM_GRID_ROW_GAP)
    }

    /// The leading edge of the grid's column in the view, which its padding
    /// surrounds.
    pub fn content_left(&self) -> f64 {
        self.row_left - SIDE_INSET
    }

    /// The width of the grid's column, padding included.
    pub fn content_width(&self) -> f64 {
        self.row_width + 2. * SIDE_INSET
    }
}

/// The measured height beyond the card width and the height of an artist heading.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridRowHeights {
    pub card_text: f64,
    pub card_text_without_artists: f64,
    pub heading: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BridgeAlbumGridRow {
    Heading { section: usize },
    Cards { positions: Range<usize>, shows_artist_line: bool },
    Detail { position: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub struct BridgeAlbumGridPlacedRow {
    pub kind: BridgeAlbumGridRow,
    pub top: f64,
    pub height: f64,
}

impl BridgeAlbumGridPlacedRow {
    /// Where the detail under this row of cards starts.
    pub fn detail_top(&self) -> f64 {
        self.top + self.height + SIDE_INSET
    }
}

/// An artist's group of the grid grouped by artist.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeAlbumGridGroup<'a> {
    /// The group's artist.
    pub section_id: &'a str,
    pub positions: BridgeAlbumGridGroupPositions,
    /// Whether each of the group's cards shows an artist line, in their order.
    pub artist_lines: &'a [bool],
}

/// An artist's group as an app in another language hands it over, which owns
/// its artist lines.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridListedGroup {
    /// The group's artist.
    pub section_id: String,
    pub positions: BridgeAlbumGridGroupPositions,
    /// Whether each of the group's cards shows an artist line, in their order.
    pub artist_lines: Vec<bool>,
}

impl BridgeAlbumGridListedGroup {
    fn group(&self) -> BridgeAlbumGridGroup<'_> {
        BridgeAlbumGridGroup {
            section_id: &self.section_id,
            positions: self.positions,
            artist_lines: &self.artist_lines,
        }
    }
}

/// The list as the rows arrange it.
#[derive(uniffi::Enum)]
pub enum BridgeAlbumGridListed {
    /// Every card in one group, where every card shows an artist line or none
    /// does.
    Flat { positions: u64, shows_artist_line: bool },
    /// A group for each artist, none until the groups have arrived.
    Grouped { groups: Vec<BridgeAlbumGridListedGroup> },
}

/// Which row each card of a list stands in at one column count. The flat grid
/// uses arithmetic indexing. Grouped rows use section starts and the indexes of
/// rows with artist credits. Making one goes over the whole list, so an app
/// keeps it while the list and the columns stay.
#[derive(Clone, PartialEq, uniffi::Object)]
pub struct BridgeAlbumGridList {
    columns: usize,
    /// The rows, headings included.
    count: usize,
    order: GridOrder,
}

/// The destination rows of one layout.
#[derive(Clone, PartialEq)]
pub struct BridgeAlbumGridRows {
    base: Arc<BaseRows>,
    detail: Option<DetailRow>,
}

#[derive(PartialEq)]
struct BaseRows {
    metrics: BridgeAlbumGridMetrics,
    heights: BridgeAlbumGridRowHeights,
    list: BridgeAlbumGridList,
}

#[derive(Clone)]
enum GridOrder {
    Flat { positions: usize, shows_artist_line: bool },
    Grouped(Arc<[SectionRows]>),
}

impl PartialEq for GridOrder {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Flat { positions, shows_artist_line },
                Self::Flat { positions: other_positions, shows_artist_line: other_line },
            ) => positions == other_positions && shows_artist_line == other_line,
            // The rows made from one list share its groups, which compare at
            // once.
            (Self::Grouped(sections), Self::Grouped(others)) => {
                Arc::ptr_eq(sections, others) || sections == others
            }
            (Self::Flat { .. }, Self::Grouped(_)) | (Self::Grouped(_), Self::Flat { .. }) => false,
        }
    }
}

/// The positions of an artist's group.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridGroupPositions {
    pub first_position: u64,
    pub album_count: u64,
}

impl BridgeAlbumGridGroupPositions {
    /// The group's list positions.
    pub fn range(&self) -> Range<usize> {
        let first = self.first_position as usize;
        first..first + self.album_count as usize
    }
}

/// The section of the card at `position` among `groups`, which are in the
/// list's order; none when none of them has the position.
#[uniffi::export]
pub fn bridge_album_grid_section_of(
    position: u64,
    groups: Vec<BridgeAlbumGridGroupPositions>,
) -> Option<u32> {
    album_grid_index_with_position(&groups, BridgeAlbumGridGroupPositions::range, position as usize)
        .map(|index| index as u32)
}

/// The index of the group or section that has `position`, among `groups` in the
/// list's order, each with the positions `positions` gives.
fn album_grid_index_with_position<T>(
    groups: &[T],
    positions: impl Fn(&T) -> Range<usize>,
    position: usize,
) -> Option<usize> {
    let index = groups.partition_point(|group| positions(group).end <= position);
    positions(groups.get(index)?).contains(&position).then_some(index)
}

#[derive(PartialEq)]
struct SectionRows {
    /// The group's artist.
    section_id: String,
    positions: Range<usize>,
    first_row: usize,
    /// The card rows of the groups before, and how many of them show an
    /// artist line.
    card_rows_before: usize,
    tall_rows_before: usize,
    rows_with_artist_line: Vec<usize>,
}

#[derive(Clone, PartialEq)]
struct DetailRow {
    row: usize,
    position: usize,
    top: f64,
    height: f64,
}

impl BridgeAlbumGridList {
    fn flat(columns: usize, positions: usize, shows_artist_line: bool) -> Self {
        Self {
            columns,
            count: positions.div_ceil(columns),
            order: GridOrder::Flat { positions, shows_artist_line },
        }
    }

    fn grouped<'a>(
        columns: usize,
        groups: impl IntoIterator<Item = BridgeAlbumGridGroup<'a>>,
    ) -> Self {
        let mut count = 0;
        let mut card_rows_before = 0;
        let mut tall_rows_before = 0;
        let sections = groups
            .into_iter()
            .map(|group| {
                let positions = group.positions.range();
                let album_count = positions.len();
                let card_rows = album_count.div_ceil(columns);
                let rows_with_artist_line: Vec<_> = group
                    .artist_lines
                    .chunks(columns)
                    .enumerate()
                    .filter_map(|(row, lines)| lines.contains(&true).then_some(row))
                    .collect();
                let occupied = SectionRows {
                    section_id: group.section_id.to_owned(),
                    positions,
                    first_row: count,
                    card_rows_before,
                    tall_rows_before,
                    rows_with_artist_line,
                };
                count += 1 + card_rows;
                card_rows_before += card_rows;
                tall_rows_before += occupied.rows_with_artist_line.len();
                occupied
            })
            .collect();
        Self { columns, count, order: GridOrder::Grouped(sections) }
    }

    /// The list's rows at `metrics`, whose column count is the list's, with no
    /// pass over the list and no detail.
    pub(crate) fn rows(
        &self,
        metrics: BridgeAlbumGridMetrics,
        heights: BridgeAlbumGridRowHeights,
    ) -> BridgeAlbumGridRows {
        assert_eq!(metrics.columns as usize, self.columns, "the metrics are of other columns");
        let base = BaseRows { metrics, heights, list: self.clone() };
        BridgeAlbumGridRows { base: Arc::new(base), detail: None }
    }

    /// The row of the card at `position`, among the rows with no detail.
    fn row_for_position(&self, position: usize) -> Option<usize> {
        match &self.order {
            GridOrder::Flat { positions, .. } => {
                (position < *positions).then_some(position / self.columns)
            }
            GridOrder::Grouped(sections) => {
                let section = &sections[self.section_with(position)?];
                Some(section.first_row + 1 + (position - section.positions.start) / self.columns)
            }
        }
    }

    /// The section that has `position`, none in the flat grid and past the
    /// last artist's cards.
    fn section_with(&self, position: usize) -> Option<usize> {
        match &self.order {
            GridOrder::Flat { .. } => None,
            GridOrder::Grouped(sections) => {
                let positions = |section: &SectionRows| section.positions.clone();
                album_grid_index_with_position(sections, positions, position)
            }
        }
    }
}

#[uniffi::export]
impl BridgeAlbumGridList {
    #[uniffi::constructor]
    pub fn new(listed: BridgeAlbumGridListed, metrics: BridgeAlbumGridMetrics) -> Arc<Self> {
        let columns = metrics.columns as usize;
        Arc::new(match listed {
            BridgeAlbumGridListed::Flat { positions, shows_artist_line } => {
                Self::flat(columns, positions as usize, shows_artist_line)
            }
            BridgeAlbumGridListed::Grouped { groups } => {
                Self::grouped(columns, groups.iter().map(BridgeAlbumGridListedGroup::group))
            }
        })
    }

    /// The section of the card at `position`, none in the flat grid and past
    /// the last artist's cards.
    pub fn section_of(&self, position: u64) -> Option<u32> {
        self.section_with(position as usize).map(|section| section as u32)
    }

    /// Whether the cards at the two positions stand in one row.
    pub fn shares_row(&self, first: u64, second: u64) -> bool {
        let row = self.row_for_position(first as usize);
        row.is_some() && row == self.row_for_position(second as usize)
    }

    /// Whether the rows of a window of the grid are under the artists this
    /// list's groups say. The window names the groups its rows are in,
    /// `window`, and `end` is the list position after its last row. Each of
    /// those groups is a group of the list with the same artist and first
    /// position, they follow one another in the list, and the last of them
    /// reaches `end`. A window with no rows names no group, and agrees with a
    /// list whose groups end at `end`. The flat grid's list has no groups and
    /// agrees with each window.
    pub fn agrees_with_window(&self, window: Vec<BridgeAlbumGridWindowGroup>, end: u64) -> bool {
        let GridOrder::Grouped(sections) = &self.order else { return true };
        let end = end as usize;
        let Some(first) = window.first() else {
            return sections.last().map_or(0, |section| section.positions.end) == end;
        };
        album_grid_index_with_position(
            sections,
            |section| section.positions.clone(),
            first.first_position as usize,
        )
        .and_then(|at| sections.get(at..at + window.len()))
        .is_some_and(|under| {
            under.iter().zip(&window).all(|(section, group)| {
                section.section_id == group.section_id
                    && section.positions.start == group.first_position as usize
            }) && under.last().is_some_and(|last| last.positions.end >= end)
        })
    }
}

impl BaseRows {
    fn card_height(&self, shows_artist_line: bool) -> f64 {
        self.metrics.card_width
            + if shows_artist_line {
                self.heights.card_text
            } else {
                self.heights.card_text_without_artists
            }
    }

    fn heading_top(&self, index: usize, section: &SectionRows) -> f64 {
        let extra = self.heights.card_text - self.heights.card_text_without_artists;
        index as f64 * (self.heights.heading + ALBUM_GRID_ROW_GAP)
            + section.card_rows_before as f64 * (self.card_height(false) + ALBUM_GRID_ROW_GAP)
            + section.tall_rows_before as f64 * extra
    }

    fn row(&self, index: usize) -> BridgeAlbumGridPlacedRow {
        let columns = self.list.columns;
        match &self.list.order {
            GridOrder::Flat { positions, shows_artist_line } => {
                let height = self.card_height(*shows_artist_line);
                let first = index * columns;
                BridgeAlbumGridPlacedRow {
                    kind: BridgeAlbumGridRow::Cards {
                        positions: first..(first + columns).min(*positions),
                        shows_artist_line: *shows_artist_line,
                    },
                    top: index as f64 * (height + ALBUM_GRID_ROW_GAP),
                    height,
                }
            }
            GridOrder::Grouped(sections) => {
                let section_index =
                    sections.partition_point(|section| section.first_row <= index) - 1;
                let section = &sections[section_index];
                let section_top = self.heading_top(section_index, section);
                if index == section.first_row {
                    return BridgeAlbumGridPlacedRow {
                        kind: BridgeAlbumGridRow::Heading { section: section_index },
                        top: section_top,
                        height: self.heights.heading,
                    };
                }
                let card_row = index - section.first_row - 1;
                let preceding_tall =
                    section.rows_with_artist_line.partition_point(|row| *row < card_row);
                let shows_artist_line =
                    section.rows_with_artist_line.get(preceding_tall) == Some(&card_row);
                let first = section.positions.start + card_row * columns;
                let extra = self.heights.card_text - self.heights.card_text_without_artists;
                BridgeAlbumGridPlacedRow {
                    kind: BridgeAlbumGridRow::Cards {
                        positions: first..(first + columns).min(section.positions.end),
                        shows_artist_line,
                    },
                    top: section_top
                        + self.heights.heading
                        + ALBUM_GRID_ROW_GAP
                        + card_row as f64 * (self.card_height(false) + ALBUM_GRID_ROW_GAP)
                        + preceding_tall as f64 * extra,
                    height: self.card_height(shows_artist_line),
                }
            }
        }
    }
}

impl BridgeAlbumGridRows {
    pub fn flat(
        metrics: BridgeAlbumGridMetrics,
        heights: BridgeAlbumGridRowHeights,
        positions: usize,
        shows_artist_line: bool,
    ) -> Self {
        BridgeAlbumGridList::flat(metrics.columns as usize, positions, shows_artist_line)
            .rows(metrics, heights)
    }

    pub fn grouped<'a>(
        metrics: BridgeAlbumGridMetrics,
        heights: BridgeAlbumGridRowHeights,
        groups: impl IntoIterator<Item = BridgeAlbumGridGroup<'a>>,
    ) -> Self {
        BridgeAlbumGridList::grouped(metrics.columns as usize, groups).rows(metrics, heights)
    }

    /// [`BridgeAlbumGridList::agrees_with_window`] of the list these rows are
    /// of.
    pub fn agrees_with_window(&self, window: Vec<BridgeAlbumGridWindowGroup>, end: u64) -> bool {
        self.base.list.agrees_with_window(window, end)
    }

    /// The same rows at another width, with no pass over the list and no
    /// detail: none when that width has other columns, which place the cards
    /// in other rows.
    pub fn resized(&self, metrics: BridgeAlbumGridMetrics) -> Option<Self> {
        (metrics.columns == self.base.metrics.columns)
            .then(|| self.base.list.rows(metrics, self.base.heights))
    }

    /// The heading row of the artist group `section`.
    pub fn heading(&self, section: usize) -> Option<BridgeAlbumGridPlacedRow> {
        self.row(self.heading_index(section)?)
    }

    /// The index of the heading row of the artist group `section`.
    pub(crate) fn heading_index(&self, section: usize) -> Option<usize> {
        let GridOrder::Grouped(sections) = &self.base.list.order else { return None };
        let first = sections.get(section)?.first_row;
        let after_detail = self.detail.as_ref().is_some_and(|detail| detail.row <= first);
        Some(first + usize::from(after_detail))
    }

    /// The index of the open album's detail row, when these rows have one.
    pub(crate) fn detail_index(&self) -> Option<usize> {
        self.detail.as_ref().map(|detail| detail.row)
    }

    /// How many artist headings start above `offset`.
    pub fn headings_above(&self, offset: f64) -> usize {
        let GridOrder::Grouped(sections) = &self.base.list.order else { return 0 };
        partition_point(sections.len(), |section| {
            self.heading(section).is_some_and(|row| row.top < offset)
        })
    }

    /// These rows with the open album's measured detail after its card row,
    /// given as the card's position and the detail's height, which is more
    /// than zero, or with none.
    pub fn with_detail(&self, detail: Option<(usize, f64)>) -> Self {
        let detail = detail.and_then(|(position, height)| {
            let row = self.base.list.row_for_position(position)?;
            let top = self.base.row(row).detail_top();
            Some(DetailRow { row: row + 1, position, top, height })
        });
        Self { base: self.base.clone(), detail }
    }

    /// The row of the open album's detail, when these rows have one.
    pub fn detail(&self) -> Option<BridgeAlbumGridPlacedRow> {
        self.detail.as_ref().map(|detail| self.placed_row(detail.row))
    }

    pub fn metrics(&self) -> BridgeAlbumGridMetrics {
        self.base.metrics
    }

    pub fn len(&self) -> usize {
        self.base.list.count + usize::from(self.detail.is_some())
    }

    pub fn is_empty(&self) -> bool {
        self.base.list.count == 0
    }

    pub fn height(&self) -> f64 {
        if self.is_empty() {
            return 0.;
        }
        let last = self.placed_row(self.len() - 1);
        last.top + last.height
    }

    /// The height of the rows with the space under them.
    pub fn content_height(&self) -> f64 {
        self.height() + BOTTOM_PADDING
    }

    pub fn row(&self, index: usize) -> Option<BridgeAlbumGridPlacedRow> {
        (index < self.len()).then(|| self.placed_row(index))
    }

    pub fn row_for_position(&self, position: usize) -> Option<usize> {
        let index = self.base.list.row_for_position(position)?;
        Some(index + usize::from(self.detail.as_ref().is_some_and(|detail| detail.row <= index)))
    }

    /// How many list positions the rows have a card at.
    pub fn position_count(&self) -> usize {
        match &self.base.list.order {
            GridOrder::Flat { positions, .. } => *positions,
            GridOrder::Grouped(sections) => {
                sections.last().map_or(0, |section| section.positions.end)
            }
        }
    }

    /// `position`, or the last position the rows have a card at when they end
    /// before it. None when they have no card.
    pub fn position_within(&self, position: usize) -> Option<usize> {
        Some(position.min(self.position_count().checked_sub(1)?))
    }

    fn placed_row(&self, index: usize) -> BridgeAlbumGridPlacedRow {
        if let Some(detail) = &self.detail {
            if index == detail.row {
                return BridgeAlbumGridPlacedRow {
                    kind: BridgeAlbumGridRow::Detail { position: detail.position },
                    top: detail.top,
                    height: detail.height,
                };
            }
            if index > detail.row {
                let mut row = self.base.row(index - 1);
                row.top += SIDE_INSET + detail.height;
                return row;
            }
        }
        self.base.row(index)
    }

    /// The half-open span of rows whose destinations overlap the viewport.
    pub fn visible_rows(&self, viewport: Range<f64>) -> Range<usize> {
        if viewport.is_empty() {
            return 0..0;
        }
        let first = self.partition_rows(|row| row.top + row.height <= viewport.start);
        let end = self.partition_rows(|row| row.top < viewport.end);
        first..end
    }

    /// The grid passes this half-open span to the list's inclusive window API.
    pub fn visible_positions(&self, viewport: Range<f64>) -> Option<Range<usize>> {
        let mut cards =
            self.visible_rows(viewport).filter_map(|index| match self.placed_row(index).kind {
                BridgeAlbumGridRow::Cards { positions, .. } => Some(positions),
                BridgeAlbumGridRow::Heading { .. } | BridgeAlbumGridRow::Detail { .. } => None,
            });
        let first = cards.next()?;
        let end = cards.next_back().map_or(first.end, |last| last.end);
        Some(first.start..end)
    }

    fn partition_rows(&self, before: impl Fn(BridgeAlbumGridPlacedRow) -> bool) -> usize {
        partition_point(self.len(), |index| before(self.placed_row(index)))
    }
}

/// The first of `count` indexes for which `before` is false, where `before`
/// holds for a prefix of them.
fn partition_point(count: usize, before: impl Fn(usize) -> bool) -> usize {
    let mut low = 0;
    let mut high = count;
    while low < high {
        let middle = low + (high - low) / 2;
        if before(middle) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}
