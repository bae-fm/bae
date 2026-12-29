//! The albums the library holds of the catalogs' listed rows, as the triggers
//! store them.

use bae_store::Store;

// Each listed row with the album that `artist_list_item_held` stores for it and
// the one that `artist_list_item_held_found` finds for it.
coven::read!(
    HeldOfListed() { item_key: String, stored_album: Option<String>, found_album: Option<String> },
    r#"
    SELECT found.item_key, stored.held_album AS stored_album, found.held_album AS found_album
    FROM artist_list_item_held_found AS found
    LEFT JOIN artist_list_item_held AS stored
           ON stored.list_key = found.list_key AND stored.artist_key = found.artist_key
              AND stored.item_key = found.item_key
    ORDER BY found.list_key, found.artist_key, found.item_key
"#
);

// How many rows `artist_list_item_held` stores.
coven::read!(
    HeldRows() { entries: u64 },
    "SELECT COUNT(*) AS entries FROM artist_list_item_held"
);

/// Each listed row the library of `store` holds an album of, with that album,
/// after checking that the stored rows are what finding them again gives, with
/// none left of a listed row that is gone.
pub async fn held_of_listed(store: &Store) -> Vec<(String, String)> {
    let rows = store.read_rows(HeldOfListedParams {}).await.expect("the rows read");
    let held: Vec<(String, String)> = rows
        .into_iter()
        .filter_map(|row| {
            assert_eq!(row.stored_album, row.found_album, "of {}", row.item_key);
            row.stored_album.map(|album| (row.item_key, album))
        })
        .collect();
    let stored = store.read_row(HeldRowsParams {}).await.expect("the rows count");
    assert_eq!(stored.entries, held.len() as u64, "a row of a listed row that is gone");
    held
}
