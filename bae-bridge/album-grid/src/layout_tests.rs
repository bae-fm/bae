use crate::{
    BridgeAlbumGridGroup, BridgeAlbumGridGroupPositions, BridgeAlbumGridMetrics,
    BridgeAlbumGridRow, BridgeAlbumGridRowHeights, BridgeAlbumGridRows,
};

pub(crate) const HEIGHTS: BridgeAlbumGridRowHeights =
    BridgeAlbumGridRowHeights { card_text: 60., card_text_without_artists: 44., heading: 50. };

pub(crate) fn group(first_position: u64, artist_lines: &[bool]) -> BridgeAlbumGridGroup<'_> {
    let album_count = artist_lines.len() as u64;
    let positions = BridgeAlbumGridGroupPositions { first_position, album_count };
    BridgeAlbumGridGroup { positions, artist_lines }
}

pub(crate) fn flat(count: usize) -> BridgeAlbumGridRows {
    BridgeAlbumGridRows::flat(BridgeAlbumGridMetrics::new(1000., false), HEIGHTS, count, true)
}

#[test]
fn card_rows() {
    let rows = flat(13);
    assert_eq!(rows.metrics().columns, 4);
    assert_eq!(rows.metrics().card_width, 218.);
    assert_eq!(rows.len(), 4);
    let card = 218. + HEIGHTS.card_text;
    for index in 0..rows.len() {
        let row = rows.row(index).unwrap();
        assert_eq!(row.top, index as f64 * (card + 32.));
        assert_eq!(row.height, card);
    }
    assert_eq!(rows.height(), 3. * (card + 32.) + card);
}

#[test]
fn grouped_before_sections() {
    let rows = BridgeAlbumGridRows::grouped(BridgeAlbumGridMetrics::new(1000., false), HEIGHTS, []);
    assert_eq!(rows.len(), 0);
    assert_eq!(rows.height(), 0.);
    assert_eq!(rows.visible_positions(0. ..760.), None);
}

#[test]
fn open_row_and_detail() {
    let rows = flat(16).with_detail(Some((5, 500.)));
    let card = 218. + HEIGHTS.card_text;
    let opening_row = rows.row(1).unwrap();
    let detail = rows.row(2).unwrap();
    assert_eq!(opening_row.height, card);
    assert_eq!(detail.kind, BridgeAlbumGridRow::Detail { position: 5 });
    assert_eq!(detail.top, opening_row.top + card + 16.);
    assert_eq!(detail.height, 500.);
    assert_eq!(rows.row(3).unwrap().top, detail.top + 500. + 32.);
    assert_eq!(rows.row_for_position(8), Some(3));
}

#[test]
fn heading_rows() {
    let rows = BridgeAlbumGridRows::grouped(
        BridgeAlbumGridMetrics::new(1000., false),
        HEIGHTS,
        [group(0, &[true; 2]), group(2, &[true; 3])],
    );
    let card = 218. + HEIGHTS.card_text;
    assert_eq!(rows.len(), 4);
    assert_eq!(rows.row(0).unwrap().kind, BridgeAlbumGridRow::Heading { section: 0 });
    assert_eq!(rows.row(0).unwrap().height, 50.);
    assert_eq!(rows.row(1).unwrap().height, card);
    assert_eq!(rows.row(2).unwrap().kind, BridgeAlbumGridRow::Heading { section: 1 });
    let cards = rows.row(3).unwrap();
    assert_eq!(cards.top, 50. + 32. + card + 32. + 50. + 32.);
    assert_eq!(cards.height, card);
    assert_eq!(
        cards.kind,
        BridgeAlbumGridRow::Cards { positions: 2..5, section: Some(1), shows_artist_line: true }
    );
    assert_eq!(rows.row_for_position(2), Some(3));
}

#[test]
fn artist_line_rows() {
    let rows = BridgeAlbumGridRows::grouped(
        BridgeAlbumGridMetrics::new(1000., false),
        HEIGHTS,
        [group(0, &[false, false, false, false, false, true, false, false, false])],
    );
    let short = 218. + HEIGHTS.card_text_without_artists;
    let tall = 218. + HEIGHTS.card_text;
    assert_eq!(rows.row(1).unwrap().height, short);
    assert_eq!(rows.row(2).unwrap().height, tall);
    let last = rows.row(3).unwrap();
    assert_eq!(last.height, short);
    assert_eq!(last.top, 50. + 32. + short + 32. + tall + 32.);
}

#[test]
fn visible_positions_skip_headings_detail_and_gaps() {
    let rows = BridgeAlbumGridRows::grouped(
        BridgeAlbumGridMetrics::new(1000., false),
        HEIGHTS,
        [group(0, &[true; 2]), group(2, &[true; 3])],
    )
    .with_detail(Some((1, 320.)));
    let opening_row = rows.row(1).unwrap();
    let detail = rows.row(2).unwrap();
    let second_group = rows.row(4).unwrap();
    assert_eq!(rows.visible_positions(0. ..opening_row.top), None);
    assert_eq!(rows.visible_positions(detail.top..detail.top + detail.height), None);
    assert_eq!(rows.visible_positions(50. ..opening_row.top), None);
    assert_eq!(rows.visible_positions(opening_row.top..second_group.top), Some(0..2));
    assert_eq!(rows.visible_positions(opening_row.top..second_group.top + 1.), Some(0..5));
    assert_eq!(rows.visible_positions(second_group.top..second_group.top), None);
}

#[test]
fn detail_after_short_last_row() {
    let rows = flat(5).with_detail(Some((4, 320.)));
    let last_card_row = rows.row(1).unwrap();
    let detail = rows.row(2).unwrap();
    assert_eq!(
        last_card_row.kind,
        BridgeAlbumGridRow::Cards { positions: 4..5, section: None, shows_artist_line: true }
    );
    assert_eq!(detail.top, last_card_row.top + last_card_row.height + 16.);
    assert_eq!(rows.height(), detail.top + detail.height);
}

#[test]
fn column_width_and_centering() {
    let capped = BridgeAlbumGridMetrics::new(1512., false);
    assert_eq!(capped.row_left, 152.);
    assert_eq!(capped.row_width, 1208.);
    assert_eq!(capped.columns, 5);
    assert_eq!(capped.card_width, 216.);
    let full = BridgeAlbumGridMetrics::new(1512., true);
    assert_eq!(full.row_left, 16.);
    assert_eq!(full.columns, 6);
    assert_eq!(BridgeAlbumGridMetrics::new(927.99, false).columns, 3);
    assert_eq!(BridgeAlbumGridMetrics::new(928., false).columns, 4);
    assert_eq!(BridgeAlbumGridMetrics::new(20., false).card_width, 0.);
}

#[test]
fn built_span_covers_visible_area() {
    let rows = flat(100_000);
    let top = 5_000_010.;
    let viewport = top..top + 982.;
    let span = rows.visible_rows(viewport.clone());
    assert!(span.len() <= 5);
    let first = rows.row(span.start).unwrap();
    let last = rows.row(span.end - 1).unwrap();
    assert!(first.top <= viewport.start);
    assert!(last.top + last.height >= viewport.end);
    assert_eq!(rows.visible_positions(viewport), Some(span.start * 4..span.end * 4));
}

/// The row pitch of the flat test grid, four columns wide.
pub(crate) const PITCH: f64 = 218. + HEIGHTS.card_text + 32.;

#[test]
fn partition_point_at_its_boundaries() {
    let rows = flat(16);
    let card = PITCH - 32.;
    assert_eq!(rows.visible_rows(0. ..card), 0..1);
    assert_eq!(rows.visible_rows(card..PITCH), 1..1);
    assert_eq!(rows.visible_rows(card..PITCH + 1.), 1..2);
    assert_eq!(rows.visible_rows(rows.height()..rows.height() + 100.), 4..4);
}

/// The list's count and its artists' groups answer a write apart, so grouped
/// rows can end before the count does.
#[test]
fn a_position_past_the_last_group_is_the_last_card() {
    let metrics = BridgeAlbumGridMetrics::new(1000., false);
    let rows = BridgeAlbumGridRows::grouped(metrics, HEIGHTS, [group(0, &[true; 3])]);
    assert_eq!(rows.position_within(3), Some(2));
}
