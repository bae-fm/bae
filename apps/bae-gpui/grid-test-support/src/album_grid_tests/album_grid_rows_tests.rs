use bae_gpui_album_grid::{
    AlbumGridAnchor, AlbumGridCarry, AlbumGridChange, AlbumGridLoaded, AlbumGridMetrics,
    AlbumGridPlaced, AlbumGridRow, AlbumGridRowHeights, AlbumGridRows, AlbumGridSlot,
};
use bae_gpui_bae_kit::{BridgeAlbumPlace, BridgeLibraryBrowseSection};
use bae_gpui_bae_kit_services::AlbumCard;

pub(super) const HEIGHTS: AlbumGridRowHeights =
    AlbumGridRowHeights { card_text: 60., card_text_without_artists: 44., heading: 50. };

fn flat(count: usize) -> AlbumGridRows {
    AlbumGridRows::flat(AlbumGridMetrics::new(1000., false), HEIGHTS, count, true)
}

pub(super) fn section(
    id: &str,
    first_position: u64,
    artist_lines: Vec<bool>,
) -> BridgeLibraryBrowseSection {
    BridgeLibraryBrowseSection {
        id: id.into(),
        title: id.into(),
        image: None,
        first_position,
        album_count: artist_lines.len() as u64,
        artist_lines,
    }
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
    let rows = AlbumGridRows::grouped(AlbumGridMetrics::new(1000., false), HEIGHTS, &[]);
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
    assert_eq!(detail.kind, AlbumGridRow::Detail { position: 5 });
    assert_eq!(detail.top, opening_row.top + card + 16.);
    assert_eq!(detail.height, 500.);
    assert_eq!(rows.row(3).unwrap().top, detail.top + 500. + 32.);
    assert_eq!(rows.row_for_position(8), Some(3));
}

#[test]
fn heading_rows() {
    let rows = AlbumGridRows::grouped(
        AlbumGridMetrics::new(1000., false),
        HEIGHTS,
        &[section("artist-one", 0, vec![true; 2]), section("artist-two", 2, vec![true; 3])],
    );
    let card = 218. + HEIGHTS.card_text;
    assert_eq!(rows.len(), 4);
    assert_eq!(rows.row(0).unwrap().kind, AlbumGridRow::Heading { section: 0 });
    assert_eq!(rows.row(0).unwrap().height, 50.);
    assert_eq!(rows.row(1).unwrap().height, card);
    assert_eq!(rows.row(2).unwrap().kind, AlbumGridRow::Heading { section: 1 });
    let cards = rows.row(3).unwrap();
    assert_eq!(cards.top, 50. + 32. + card + 32. + 50. + 32.);
    assert_eq!(cards.height, card);
    assert_eq!(
        cards.kind,
        AlbumGridRow::Cards { positions: 2..5, section: Some(1), shows_artist_line: true }
    );
    assert_eq!(rows.row_for_position(2), Some(3));
}

#[test]
fn artist_line_rows() {
    let rows = AlbumGridRows::grouped(
        AlbumGridMetrics::new(1000., false),
        HEIGHTS,
        &[section("artist", 0, vec![false, false, false, false, false, true, false, false, false])],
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
    let rows = AlbumGridRows::grouped(
        AlbumGridMetrics::new(1000., false),
        HEIGHTS,
        &[section("artist-one", 0, vec![true; 2]), section("artist-two", 2, vec![true; 3])],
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
        AlbumGridRow::Cards { positions: 4..5, section: None, shows_artist_line: true }
    );
    assert_eq!(detail.top, last_card_row.top + last_card_row.height + 16.);
    assert_eq!(rows.height(), detail.top + detail.height);
}

#[test]
fn column_width_and_centering() {
    let capped = AlbumGridMetrics::new(1512., false);
    assert_eq!(capped.row_left, 152.);
    assert_eq!(capped.row_width, 1208.);
    assert_eq!(capped.columns, 5);
    assert_eq!(capped.card_width, 216.);
    let full = AlbumGridMetrics::new(1512., true);
    assert_eq!(full.row_left, 16.);
    assert_eq!(full.columns, 6);
    assert_eq!(AlbumGridMetrics::new(927.99, false).columns, 3);
    assert_eq!(AlbumGridMetrics::new(928., false).columns, 4);
    assert_eq!(AlbumGridMetrics::new(20., false).card_width, 0.);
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

fn card(position: usize) -> AlbumCard {
    AlbumCard { album_id: format!("a{position}"), section_id: None }
}

fn loaded_card(position: usize) -> Option<AlbumCard> {
    Some(card(position))
}

fn anchored(position: usize, delta: f64) -> Option<AlbumGridAnchor> {
    Some(AlbumGridAnchor::at(position, delta, &loaded_card))
}

/// The row pitch of the flat test grid, four columns wide.
const PITCH: f64 = 218. + HEIGHTS.card_text + 32.;

#[test]
fn scroll_sets_anchor() {
    let anchor = AlbumGridAnchor::on_top(&flat(80), PITCH * 3. + 10., &loaded_card, None);
    assert_eq!(anchor, anchored(12, 10.));
}

#[test]
fn half_scrolled_row_gives_way() {
    let anchor = AlbumGridAnchor::on_top(&flat(80), PITCH * 3.6, &loaded_card, None).unwrap();
    assert_eq!(anchor.position(), 16);
    assert!(anchor.delta < 0.);
}

#[test]
fn anchor_offset() {
    let rows = flat(80);
    assert_eq!(anchored(8, 0.).unwrap().offset(&rows), Some(2. * PITCH));
}

#[test]
fn detail_opens_above_anchor() {
    let anchor = anchored(12, 10.).unwrap();
    let rows = flat(80);
    // A detail under the row above the anchor takes its height and its gap, and
    // the offset goes as far, so the anchor stays where it stands on screen.
    let opened = rows.with_detail(Some((8, 900.)));
    assert_eq!(anchor.offset(&opened).unwrap(), anchor.offset(&rows).unwrap() + 16. + 900.);
}

/// The rows with a detail under the row of position 8, and the detail's top.
fn with_an_open_row() -> (AlbumGridRows, f64) {
    let rows = flat(80).with_detail(Some((8, 900.)));
    let top = rows.detail().expect("the rows have the detail").top;
    (rows, top)
}

/// The anchor at `offset` in rows whose detail is under `card(8)`.
fn on_detail(rows: &AlbumGridRows, offset: f64) -> AlbumGridAnchor {
    AlbumGridAnchor::on_top(rows, offset, &loaded_card, Some(&card(8))).unwrap()
}

#[test]
fn detail_anchor() {
    let (rows, top) = with_an_open_row();
    let anchor = on_detail(&rows, top + 20.);
    let slot = AlbumGridSlot::Detail { card: card(8), position: 8 };
    assert_eq!(anchor, AlbumGridAnchor { slot, delta: 20. });
    assert_eq!(anchor.offset(&rows), Some(top + 20.));
}

#[test]
fn detail_stays_on_top() {
    let (rows, top) = with_an_open_row();
    let anchor = on_detail(&rows, top + 700.);
    assert_eq!((anchor.position(), anchor.delta), (8, 700.));
}

#[test]
fn click_anchors_card() {
    let rows = flat(80);
    let offset = PITCH * 3. + 10.;
    let row = rows.row(rows.row_for_position(20).unwrap()).unwrap();
    let anchor = AlbumGridAnchor::on_card(card(20), 20, offset, row.top);
    assert_eq!(anchor.delta, 10. - 2. * PITCH);
    assert_eq!(anchor.offset(&rows), Some(offset));
}

/// Carry `anchor` into flat rows where core places the anchored card at
/// `place`, and `card_at` names each position's album.
fn carry(
    anchor: &mut Option<AlbumGridAnchor>,
    change: AlbumGridChange,
    card_at: impl Fn(usize) -> Option<AlbumCard>,
    place: Option<Option<u64>>,
) -> AlbumGridCarry {
    let place_of = |_: &AlbumCard| match place {
        None => AlbumGridPlaced::Unanswered,
        Some(None) => AlbumGridPlaced::Gone,
        Some(Some(position)) => {
            AlbumGridPlaced::At(BridgeAlbumPlace { position, section_id: None })
        }
    };
    AlbumGridAnchor::carry(
        anchor,
        change,
        &flat(80),
        &AlbumGridLoaded { card_at: &card_at, place_of: &place_of },
    )
}

#[test]
fn a_failed_place_read_keeps_the_list_position() {
    let mut anchor = anchored(12, 10.);
    let card_at = |position: usize| Some(card(100 + position));
    let place_of = |_: &AlbumCard| AlbumGridPlaced::Unread;
    let carried = AlbumGridAnchor::carry(
        &mut anchor,
        AlbumGridChange::Order,
        &flat(80),
        &AlbumGridLoaded { card_at: &card_at, place_of: &place_of },
    );
    assert_eq!(carried, AlbumGridCarry::Ready);
    let anchor = anchor.unwrap();
    assert_eq!((anchor.position(), anchor.delta), (12, 10.));
    assert_eq!(anchor.card(), Some(&card(112)));
}

#[test]
fn another_cards_place_moves_nothing() {
    let mut anchor = anchored(12, 10.);
    // Core has placed another card, and not yet the anchored one.
    let place_of = |asked: &AlbumCard| {
        if *asked == card(0) {
            AlbumGridPlaced::At(BridgeAlbumPlace { position: 0, section_id: None })
        } else {
            AlbumGridPlaced::Unanswered
        }
    };
    let carried = AlbumGridAnchor::carry(
        &mut anchor,
        AlbumGridChange::Same,
        &flat(80),
        &AlbumGridLoaded { card_at: &loaded_card, place_of: &place_of },
    );
    assert_eq!(carried, AlbumGridCarry::Ready);
    assert_eq!(anchor, anchored(12, 10.));
}

#[test]
fn an_album_past_the_loaded_rows_follows_its_place() {
    // So many albums came before the anchored one that the rows loaded now
    // start after its old position.
    let mut anchor = anchored(12, 10.);
    let unloaded = |_: usize| None;
    assert_eq!(
        carry(&mut anchor, AlbumGridChange::Albums, unloaded, None),
        AlbumGridCarry::Wait { position: None }
    );
    assert_eq!(
        carry(&mut anchor, AlbumGridChange::Albums, unloaded, Some(Some(40))),
        AlbumGridCarry::Wait { position: Some(40) }
    );
    let moved = |position: usize| (position == 40).then(|| card(12));
    assert_eq!(
        carry(&mut anchor, AlbumGridChange::Albums, moved, Some(Some(40))),
        AlbumGridCarry::Ready
    );
    let anchor = anchor.unwrap();
    assert_eq!((anchor.position(), anchor.delta), (40, 10.));
    assert_eq!(anchor.card(), Some(&card(12)));
}

#[test]
fn anchored_album_follows_its_place() {
    // Four albums came before the anchored one.
    let moved = |position: usize| Some(card(position.checked_sub(4).unwrap_or(100 + position)));
    let mut anchor = anchored(12, 10.);
    assert_eq!(
        carry(&mut anchor, AlbumGridChange::Albums, moved, None),
        AlbumGridCarry::Wait { position: None }
    );
    assert_eq!(
        carry(&mut anchor, AlbumGridChange::Albums, moved, Some(Some(16))),
        AlbumGridCarry::Ready
    );
    let anchor = anchor.unwrap();
    assert_eq!((anchor.position(), anchor.delta), (16, 10.));
    assert_eq!(anchor.card(), Some(&card(12)));
}

#[test]
fn carried_album_takes_row_start() {
    // The new order puts the anchored album third in the fifth row.
    let reordered = |position: usize| Some(card(if position == 18 { 12 } else { 100 + position }));
    let mut anchor = anchored(12, 10.);
    assert_eq!(
        carry(&mut anchor, AlbumGridChange::Order, |_| None, Some(Some(18))),
        AlbumGridCarry::Wait { position: Some(18) }
    );
    assert_eq!(
        carry(&mut anchor, AlbumGridChange::Order, reordered, Some(Some(18))),
        AlbumGridCarry::Ready
    );
    let anchor = anchor.unwrap();
    assert_eq!((anchor.position(), anchor.delta), (16, 10.));
    assert_eq!(anchor.card(), Some(&card(116)));
}

#[test]
fn release_ends_anchor() {
    let mut anchor = anchored(5, 0.);
    assert_eq!(
        carry(&mut anchor, AlbumGridChange::Order, loaded_card, Some(None)),
        AlbumGridCarry::Ready
    );
    assert_eq!(anchor, None);
}

#[test]
fn partition_point_at_its_boundaries() {
    let rows = flat(16);
    let card = PITCH - 32.;
    assert_eq!(rows.visible_rows(0. ..card), 0..1);
    assert_eq!(rows.visible_rows(card..PITCH), 1..1);
    assert_eq!(rows.visible_rows(card..PITCH + 1.), 1..2);
    assert_eq!(rows.visible_rows(rows.height()..rows.height() + 100.), 4..4);
}
