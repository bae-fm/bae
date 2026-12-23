//! Which rows the grid lays its cards, headings and the open album's detail
//! out in, at each column count.

use bae_gpui_album_grid::{AlbumGridMetrics, AlbumGridRow, AlbumGridRows};

use super::album_grid_rows_tests::{section, HEIGHTS};

/// The metrics of a view just wide enough for `columns` cards, which is five
/// at most.
fn metrics(columns: usize) -> AlbumGridMetrics {
    let metrics = AlbumGridMetrics::new(232. * columns as f64, false);
    assert_eq!(metrics.columns, columns);
    metrics
}

fn kinds(rows: &AlbumGridRows) -> Vec<AlbumGridRow> {
    (0..rows.len()).map(|index| rows.row(index).expect("a row of the rows").kind).collect()
}

fn heading(section: usize) -> AlbumGridRow {
    AlbumGridRow::Heading { section }
}

fn cards(positions: std::ops::Range<usize>, section: Option<usize>) -> AlbumGridRow {
    AlbumGridRow::Cards { positions, section, shows_artist_line: true }
}

fn detail(position: usize) -> AlbumGridRow {
    AlbumGridRow::Detail { position }
}

/// Two artists' groups of three and two cards, with the detail open under the
/// first card of the second group.
fn grouped(columns: usize) -> Vec<AlbumGridRow> {
    let sections = [section("artist-a", 0, vec![true; 3]), section("artist-b", 3, vec![true; 2])];
    let rows = AlbumGridRows::grouped(metrics(columns), HEIGHTS, &sections);
    kinds(&rows.with_detail(Some((3, 300.))))
}

/// The rows of [`grouped`] where each group fits one row.
fn one_row_a_group() -> Vec<AlbumGridRow> {
    vec![heading(0), cards(0..3, Some(0)), heading(1), cards(3..5, Some(1)), detail(3)]
}

mod grouped_layout_rows {
    use super::*;

    #[test]
    fn one_column() {
        let expected = vec![
            heading(0),
            cards(0..1, Some(0)),
            cards(1..2, Some(0)),
            cards(2..3, Some(0)),
            heading(1),
            cards(3..4, Some(1)),
            detail(3),
            cards(4..5, Some(1)),
        ];
        assert_eq!(grouped(1), expected);
    }

    #[test]
    fn two_columns() {
        let expected = vec![
            heading(0),
            cards(0..2, Some(0)),
            cards(2..3, Some(0)),
            heading(1),
            cards(3..5, Some(1)),
            detail(3),
        ];
        assert_eq!(grouped(2), expected);
    }

    #[test]
    fn three_columns() {
        assert_eq!(grouped(3), one_row_a_group());
    }

    #[test]
    fn four_columns() {
        assert_eq!(grouped(4), one_row_a_group());
    }

    #[test]
    fn five_columns() {
        assert_eq!(grouped(5), one_row_a_group());
    }
}

#[test]
fn expansion_in_artist_section() {
    let sections = [
        section("artist-a", 0, vec![true; 5]),
        section("artist-b", 5, vec![true; 4]),
        section("artist-c", 9, vec![true; 3]),
    ];
    let rows = AlbumGridRows::grouped(metrics(3), HEIGHTS, &sections);
    let expected = [
        heading(1),
        cards(5..8, Some(1)),
        cards(8..9, Some(1)),
        detail(8),
        heading(2),
        cards(9..12, Some(2)),
    ];
    assert_eq!(kinds(&rows.with_detail(Some((8, 300.))))[3..], expected);
}

/// Flat rows of `count` cards in `columns`, with the detail of the card at
/// `open`.
fn flat(count: usize, columns: usize, open: usize) -> Vec<AlbumGridRow> {
    let rows = AlbumGridRows::flat(metrics(columns), HEIGHTS, count, true);
    kinds(&rows.with_detail(Some((open, 300.))))
}

#[test]
fn detail_takes_the_next_row() {
    let expected = [cards(0..3, None), cards(3..6, None), detail(4), cards(6..7, None)];
    assert_eq!(flat(7, 3, 4), expected);
}

mod column_count_keeps_identity {
    use super::*;

    #[test]
    fn four_columns_put_the_detail_after_position_seven() {
        let expected = [cards(0..4, None), cards(4..8, None), detail(5), cards(8..10, None)];
        assert_eq!(flat(10, 4, 5), expected);
    }

    #[test]
    fn three_columns_put_the_detail_after_position_five() {
        let expected = [
            cards(0..3, None),
            cards(3..6, None),
            detail(5),
            cards(6..9, None),
            cards(9..10, None),
        ];
        assert_eq!(flat(10, 3, 5), expected);
    }
}
