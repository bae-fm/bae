//! The artists' groups a window of the grouped grid says its rows are in,
//! with where each starts, as the list's view places them.

use super::*;
use bae_bridge_album_grid::BridgeAlbumGridWindowGroup;
use bae_bridge_shared::lists::values::RowsBefore;

fn by_artist(direction: BridgeSortDirection) -> [BridgeSortCriterion; 1] {
    [BridgeSortCriterion { field: BridgeSortField::Artist, direction }]
}

/// The window of `limit` rows of the grouped grid under `sort`.
async fn read_of(db: &Store, sort: &[BridgeSortCriterion], window: ListWindow) -> AlbumWindowRead {
    subscribe_album_window(db, sort, true, window, Vec::new())
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
}

/// What the position's live query of the grouped grid first delivers for
/// `key`.
async fn before(db: &Store, sort: &[BridgeSortCriterion], key: OrderKey) -> RowsBefore {
    subscribe_album_position(db, sort, true, key)
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
}

/// The groups of `window`, placed by the position of its key.
async fn groups_of(
    db: &Store,
    sort: &[BridgeSortCriterion],
    window: ListWindow,
) -> Vec<BridgeAlbumGridWindowGroup> {
    let before = match window.from.clone() {
        None => RowsBefore { row: 0, group: 0 },
        Some(key) => before(db, sort, key).await,
    };
    read_of(db, sort, window).await.groups.listed(before)
}

/// The groups of `sections` as a window's rows name them.
fn named(sections: &[BridgeLibraryBrowseSection]) -> Vec<BridgeAlbumGridWindowGroup> {
    sections
        .iter()
        .map(|section| BridgeAlbumGridWindowGroup {
            section_id: section.id.clone(),
            first_position: section.first_position,
        })
        .collect()
}

/// The window from the row at `position` of the grid under `sort`.
async fn from_position(
    db: &Store,
    sort: &[BridgeSortCriterion],
    position: u64,
    limit: u64,
) -> ListWindow {
    from_key(key_of_row(db, sort, true, position).await, limit)
}

#[tokio::test]
async fn a_windows_groups_start_where_the_ascending_sections_do() {
    // Groups of one, two and two rows.
    let (db, _dir) = grouped_library().await;
    let sort = by_artist(BridgeSortDirection::Ascending);
    let sections = sections_under(&db, &sort).await;
    assert_eq!(groups_of(&db, &sort, top(10)).await, named(&sections));
    let inside_and_across = from_position(&db, &sort, 2, 2).await;
    assert_eq!(groups_of(&db, &sort, inside_and_across).await, named(&sections[1..]));
    let at_a_group = from_position(&db, &sort, 3, 10).await;
    assert_eq!(groups_of(&db, &sort, at_a_group).await, named(&sections[2..]));
}

#[tokio::test]
async fn a_windows_groups_start_where_the_descending_sections_do() {
    // Groups of two, two and one rows.
    let (db, _dir) = grouped_library().await;
    let sort = by_artist(BridgeSortDirection::Descending);
    let sections = sections_under(&db, &sort).await;
    assert_eq!(groups_of(&db, &sort, top(10)).await, named(&sections));
    let inside_and_across = from_position(&db, &sort, 1, 2).await;
    assert_eq!(groups_of(&db, &sort, inside_and_across).await, named(&sections[..2]));
    let at_a_group = from_position(&db, &sort, 4, 10).await;
    assert_eq!(groups_of(&db, &sort, at_a_group).await, named(&sections[2..]));
}

/// The window's key can outlive its row: when that row was the last of its
/// artist from the key on, the window begins at the next group.
#[tokio::test]
async fn a_window_past_its_keys_group_starts_the_next_group_at_its_first_row() {
    let (db, _dir) = grouped_library().await;
    let sort = by_artist(BridgeSortDirection::Ascending);
    // The second group's second album, Album D.
    let window = from_position(&db, &sort, 2, 10).await;
    delete_release(&test_records(&db), &grouped_release(3)).await;
    let sections = sections_under(&db, &sort).await;
    assert_eq!(groups_of(&db, &sort, window).await, named(&sections[2..]));
}

#[tokio::test]
async fn a_flat_window_has_no_groups() {
    let (db, _dir) = grouped_library().await;
    let read = subscribe_album_window(&db, &[], false, top(10), Vec::new())
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(read.groups.listed(RowsBefore { row: 0, group: 0 }), []);
}
