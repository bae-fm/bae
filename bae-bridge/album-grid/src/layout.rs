use std::{ops::Range, rc::Rc};

/// The space between rows and between the cards of a row.
pub const ALBUM_GRID_ROW_GAP: f64 = 32.;
/// The space beside the rows, and between a card and the detail under it.
pub(crate) const SIDE_INSET: f64 = 16.;

/// Horizontal destinations at the available width, in logical points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeAlbumGridMetrics {
    pub row_left: f64,
    pub row_width: f64,
    pub columns: usize,
    pub card_width: f64,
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
            columns,
            card_width: (row_width - (columns - 1) as f64 * ALBUM_GRID_ROW_GAP) / columns as f64,
        }
    }

    /// The left edge of the card in `column`.
    pub fn card_left(&self, column: usize) -> f64 {
        self.row_left + column as f64 * (self.card_width + ALBUM_GRID_ROW_GAP)
    }

    /// The left edge of the grid's column in the view, which its padding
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
#[derive(Clone, Copy, Debug)]
pub struct BridgeAlbumGridRowHeights {
    pub card_text: f64,
    pub card_text_without_artists: f64,
    pub heading: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BridgeAlbumGridRow {
    Heading { section: usize },
    Cards { positions: Range<usize>, section: Option<usize>, shows_artist_line: bool },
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
    pub first_position: u64,
    pub album_count: u64,
    /// Whether each of the group's cards shows an artist line, in their order.
    pub artist_lines: &'a [bool],
}

/// The destination rows of one layout. The flat grid uses arithmetic indexing.
/// Grouped rows use section starts and the indexes of rows with artist credits.
#[derive(Clone)]
pub struct BridgeAlbumGridRows {
    base: Rc<BaseRows>,
    detail: Option<DetailRow>,
}

struct BaseRows {
    metrics: BridgeAlbumGridMetrics,
    heights: BridgeAlbumGridRowHeights,
    count: usize,
    order: GridOrder,
}

enum GridOrder {
    Flat { positions: usize, shows_artist_line: bool },
    Grouped(Rc<[SectionRows]>),
}

struct SectionRows {
    positions: Range<usize>,
    first_row: usize,
    /// The card rows of the groups before, and how many of them show an
    /// artist line.
    card_rows_before: usize,
    tall_rows_before: usize,
    rows_with_artist_line: Vec<usize>,
}

#[derive(Clone)]
struct DetailRow {
    row: usize,
    position: usize,
    top: f64,
    height: f64,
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
        match &self.order {
            GridOrder::Flat { positions, shows_artist_line } => {
                let height = self.card_height(*shows_artist_line);
                let first = index * self.metrics.columns;
                BridgeAlbumGridPlacedRow {
                    kind: BridgeAlbumGridRow::Cards {
                        positions: first..(first + self.metrics.columns).min(*positions),
                        section: None,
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
                let first = section.positions.start + card_row * self.metrics.columns;
                let extra = self.heights.card_text - self.heights.card_text_without_artists;
                BridgeAlbumGridPlacedRow {
                    kind: BridgeAlbumGridRow::Cards {
                        positions: first..(first + self.metrics.columns).min(section.positions.end),
                        section: Some(section_index),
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

    fn row_for_position(&self, position: usize) -> Option<usize> {
        let columns = self.metrics.columns;
        match &self.order {
            GridOrder::Flat { positions, .. } => {
                (position < *positions).then_some(position / columns)
            }
            GridOrder::Grouped(sections) => {
                let index = sections.partition_point(|section| section.positions.end <= position);
                let section = sections.get(index)?;
                section
                    .positions
                    .contains(&position)
                    .then(|| section.first_row + 1 + (position - section.positions.start) / columns)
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
        Self {
            base: Rc::new(BaseRows {
                metrics,
                heights,
                count: positions.div_ceil(metrics.columns),
                order: GridOrder::Flat { positions, shows_artist_line },
            }),
            detail: None,
        }
    }

    pub fn grouped<'a>(
        metrics: BridgeAlbumGridMetrics,
        heights: BridgeAlbumGridRowHeights,
        groups: impl IntoIterator<Item = BridgeAlbumGridGroup<'a>>,
    ) -> Self {
        let mut count = 0;
        let mut card_rows_before = 0;
        let mut tall_rows_before = 0;
        let sections = groups
            .into_iter()
            .map(|group| {
                let first = group.first_position as usize;
                let album_count = group.album_count as usize;
                let card_rows = album_count.div_ceil(metrics.columns);
                let rows_with_artist_line: Vec<_> = group
                    .artist_lines
                    .chunks(metrics.columns)
                    .enumerate()
                    .filter_map(|(row, lines)| lines.contains(&true).then_some(row))
                    .collect();
                let occupied = SectionRows {
                    positions: first..first + album_count,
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
        Self {
            base: Rc::new(BaseRows {
                metrics,
                heights,
                count,
                order: GridOrder::Grouped(sections),
            }),
            detail: None,
        }
    }

    /// The same rows at another width, with no pass over the list and no
    /// detail: none when that width has other columns, which place the cards
    /// in other rows.
    pub fn resized(&self, metrics: BridgeAlbumGridMetrics) -> Option<Self> {
        if metrics.columns != self.base.metrics.columns {
            return None;
        }
        let order = match &self.base.order {
            GridOrder::Flat { positions, shows_artist_line } => {
                GridOrder::Flat { positions: *positions, shows_artist_line: *shows_artist_line }
            }
            GridOrder::Grouped(sections) => GridOrder::Grouped(sections.clone()),
        };
        Some(Self {
            base: Rc::new(BaseRows {
                metrics,
                heights: self.base.heights,
                count: self.base.count,
                order,
            }),
            detail: None,
        })
    }

    /// The heading row of the artist group `section`.
    pub fn heading(&self, section: usize) -> Option<BridgeAlbumGridPlacedRow> {
        let GridOrder::Grouped(sections) = &self.base.order else { return None };
        let first = sections.get(section)?.first_row;
        let after_detail = self.detail.as_ref().is_some_and(|detail| detail.row <= first);
        self.row(first + usize::from(after_detail))
    }

    /// How many artist headings start above `offset`.
    pub fn headings_above(&self, offset: f64) -> usize {
        let GridOrder::Grouped(sections) = &self.base.order else { return 0 };
        partition_point(sections.len(), |section| {
            self.heading(section).is_some_and(|row| row.top < offset)
        })
    }

    /// These rows with the open album's measured detail after its card row,
    /// given as the card's position and the detail's height, which is more
    /// than zero, or with none.
    pub fn with_detail(&self, detail: Option<(usize, f64)>) -> Self {
        let detail = detail.and_then(|(position, height)| {
            let row = self.base.row_for_position(position)?;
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
        self.base.count + usize::from(self.detail.is_some())
    }

    pub fn is_empty(&self) -> bool {
        self.base.count == 0
    }

    pub fn height(&self) -> f64 {
        if self.is_empty() {
            return 0.;
        }
        let last = self.placed_row(self.len() - 1);
        last.top + last.height
    }

    pub fn row(&self, index: usize) -> Option<BridgeAlbumGridPlacedRow> {
        (index < self.len()).then(|| self.placed_row(index))
    }

    pub fn row_for_position(&self, position: usize) -> Option<usize> {
        let index = self.base.row_for_position(position)?;
        Some(index + usize::from(self.detail.as_ref().is_some_and(|detail| detail.row <= index)))
    }

    /// How many list positions the rows have a card at.
    pub fn position_count(&self) -> usize {
        match &self.base.order {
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
