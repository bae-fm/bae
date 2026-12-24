use crate::{
    layout_tests::{flat, PITCH},
    BridgeAlbumGridAnchor, BridgeAlbumGridCarry, BridgeAlbumGridChange, BridgeAlbumGridKeptPlace,
    BridgeAlbumGridRows, BridgeAlbumGridSlot, BridgeAlbumGridWindowMark,
};

fn on_card(position: usize, delta: f64) -> BridgeAlbumGridAnchor {
    BridgeAlbumGridAnchor { slot: BridgeAlbumGridSlot::Card(position as u64), delta }
}

#[test]
fn scroll_sets_anchor() {
    let anchor = BridgeAlbumGridAnchor::on_top(&flat(80), PITCH * 3. + 10.);
    assert_eq!(anchor, Some(on_card(12, 10.)));
}

#[test]
fn the_top_has_no_slot_on_top() {
    assert_eq!(BridgeAlbumGridAnchor::on_top(&flat(80), 0.), None);
    // The scroll view bounces past the top.
    assert_eq!(BridgeAlbumGridAnchor::on_top(&flat(80), -5.), None);
}

#[test]
fn half_scrolled_row_gives_way() {
    let anchor = BridgeAlbumGridAnchor::on_top(&flat(80), PITCH * 3.6).unwrap();
    assert_eq!(anchor.slot, BridgeAlbumGridSlot::Card(16));
    assert!(anchor.delta < 0.);
}

#[test]
fn anchor_offset() {
    assert_eq!(on_card(8, 0.).offset(&flat(80)), Some(2. * PITCH));
}

#[test]
fn detail_opens_above_anchor() {
    let anchor = on_card(12, 10.);
    let rows = flat(80);
    // A detail under the row above the anchor takes its height and its gap, and
    // the offset goes as far, so the anchor stays where it stands on screen.
    let opened = rows.with_detail(Some((8, 900.)));
    assert_eq!(anchor.offset(&opened).unwrap(), anchor.offset(&rows).unwrap() + 16. + 900.);
}

/// The rows with a detail under the row of position 8, and the detail's top.
fn with_an_open_row() -> (BridgeAlbumGridRows, f64) {
    let rows = flat(80).with_detail(Some((8, 900.)));
    let top = rows.detail().expect("the rows have the detail").top;
    (rows, top)
}

#[test]
fn detail_anchor() {
    let (rows, top) = with_an_open_row();
    let anchor = BridgeAlbumGridAnchor::on_top(&rows, top + 20.).unwrap();
    assert_eq!(anchor.slot, BridgeAlbumGridSlot::Detail(8));
    assert_eq!(anchor.delta, 20.);
    assert_eq!(anchor.offset(&rows), Some(top + 20.));
}

#[test]
fn detail_stays_on_top() {
    let (rows, top) = with_an_open_row();
    let anchor = BridgeAlbumGridAnchor::on_top(&rows, top + 700.).unwrap();
    assert_eq!((anchor.slot, anchor.delta), (BridgeAlbumGridSlot::Detail(8), 700.));
}

#[test]
fn the_gap_under_a_detail_gives_the_next_row() {
    let (rows, top) = with_an_open_row();
    let anchor = BridgeAlbumGridAnchor::on_top(&rows, top + 900. + 16.).unwrap();
    assert_eq!((anchor.slot, anchor.delta), (BridgeAlbumGridSlot::Card(12), -16.));
}

#[test]
fn the_open_row_stays_on_top_until_half_its_card_is_past() {
    let (rows, _) = with_an_open_row();
    let half = (PITCH - 32.) / 2.;
    let anchor = BridgeAlbumGridAnchor::on_top(&rows, 2. * PITCH + half - 4.).unwrap();
    assert_eq!(anchor.slot, BridgeAlbumGridSlot::Card(8));
}

#[test]
fn click_anchors_card() {
    let rows = flat(80);
    let offset = PITCH * 3. + 10.;
    let row = rows.row(rows.row_for_position(20).unwrap()).unwrap();
    let anchor = BridgeAlbumGridAnchor::on_card(20, offset, row.top);
    assert_eq!(anchor.delta, 10. - 2. * PITCH);
    assert_eq!(anchor.offset(&rows), Some(offset));
}

/// Carry the anchor on the card at position 12 into flat rows.
fn carry(change: BridgeAlbumGridChange, place: BridgeAlbumGridKeptPlace) -> BridgeAlbumGridCarry {
    on_card(12, 10.).carry(change, &flat(80), place)
}

#[test]
fn a_failed_place_read_keeps_the_list_position() {
    let carried = carry(BridgeAlbumGridChange::Order, BridgeAlbumGridKeptPlace::Unread);
    assert_eq!(carried, BridgeAlbumGridCarry::Move(on_card(12, 10.)));
}

#[test]
fn an_unanswered_place_moves_nothing_in_the_same_list() {
    let carried = carry(BridgeAlbumGridChange::Same, BridgeAlbumGridKeptPlace::Unanswered);
    assert_eq!(carried, BridgeAlbumGridCarry::Keep);
}

#[test]
fn an_album_past_the_loaded_rows_follows_its_place() {
    // So many albums came before the anchored one that the rows loaded now
    // start after its old position.
    let change = BridgeAlbumGridChange::Albums;
    assert_eq!(
        carry(change, BridgeAlbumGridKeptPlace::Unanswered),
        BridgeAlbumGridCarry::Wait { position: None }
    );
    assert_eq!(
        carry(change, BridgeAlbumGridKeptPlace::Unloaded(40)),
        BridgeAlbumGridCarry::Wait { position: Some(40) }
    );
    assert_eq!(
        carry(change, BridgeAlbumGridKeptPlace::Loaded(40)),
        BridgeAlbumGridCarry::Move(on_card(40, 10.))
    );
}

#[test]
fn another_album_at_the_place_waits() {
    let carried = carry(BridgeAlbumGridChange::Albums, BridgeAlbumGridKeptPlace::AnotherAlbum);
    assert_eq!(carried, BridgeAlbumGridCarry::Wait { position: None });
}

#[test]
fn carried_album_takes_row_start() {
    // The new order puts the anchored album third in the fifth row.
    let carried = carry(BridgeAlbumGridChange::Order, BridgeAlbumGridKeptPlace::Loaded(18));
    assert_eq!(carried, BridgeAlbumGridCarry::Move(on_card(16, 10.)));
}

#[test]
fn the_windows_mark_gives_the_place() {
    use crate::{BridgeAlbumGridKeptPlace as Place, BridgeAlbumGridPlaced as Placed};
    let window = |start, row| Some(BridgeAlbumGridWindowMark { start, row_count: 8, row });
    let at = |mark| Place::of(Placed::At(40), mark);
    assert_eq!(at(None), Place::Unanswered);
    assert_eq!(at(window(0, None)), Place::Unloaded(40));
    assert_eq!(at(window(36, None)), Place::AnotherAlbum);
    assert_eq!(at(window(36, Some(2))), Place::Loaded(38));
    assert_eq!(Place::of(Placed::Unanswered, window(36, Some(4))), Place::Loaded(40));
    assert_eq!(Place::of(Placed::Gone, window(36, None)), Place::Gone);
    assert_eq!(Place::of(Placed::Unread, window(36, Some(4))), Place::Unread);
}

#[test]
fn release_ends_anchor() {
    let carried = carry(BridgeAlbumGridChange::Order, BridgeAlbumGridKeptPlace::Gone);
    assert_eq!(carried, BridgeAlbumGridCarry::Release);
}
