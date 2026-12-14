//! What tests of other crates read of the albums, composers and works the
//! library lists.

use bae_records::DbAlbum;
use bae_store::Store;

// The albums the grid lists, newest first, ties by id: the rows of the
// listing table, each with its album.
coven::read!(
    ListedAlbums,
    r#"
    SELECT album.*
    FROM @crate::fragments::AlbumListing AS listing
    JOIN @bae_records::records::fragments::AlbumRow AS album
      ON album.row_album_id = listing.album_id
    ORDER BY listing.created_at DESC, listing.album_id
"#
);

/// The albums of `store` that the grid lists, newest first, ties by id.
pub async fn listed_albums(store: &Store) -> Vec<DbAlbum> {
    let rows = store.read_rows(ListedAlbumsParams {}).await.unwrap();
    rows.into_iter().map(|row| row.album.into_album().unwrap()).collect()
}

// Each artist the composer list shows, by name, with how many works it is
// credited on.
coven::read!(
    ListedComposerWorks { name: String, work_count: i64 },
    r#"
    SELECT listing.name, listing.work_count
    FROM @crate::fragments::ComposerListing AS listing
    ORDER BY listing.name_sort_key, listing.person_id
"#
);

/// The names of the composers of `store` that the composer list shows, in name
/// order, each with how many works it is credited on.
pub async fn listed_composers(store: &Store) -> Vec<(String, i64)> {
    let rows = store.read_rows(ListedComposerWorksParams {}).await.unwrap();
    rows.into_iter().map(|row| (row.name, row.work_count)).collect()
}

// Each work, by title, with its composers' names joined in credit order.
coven::read!(
    NamedWorks { composers: Option<String> },
    r#"
    SELECT work.title, work.composers
    FROM @bae_records::records::browse_fragments::WorkSummary AS work
    ORDER BY work.title, work.work_id
"#
);

/// Each work of `store`, by title, with its composers' names joined in credit
/// order.
pub async fn named_works(store: &Store) -> Vec<(String, Option<String>)> {
    let rows = store.read_rows(NamedWorksParams {}).await.unwrap();
    rows.into_iter().map(|row| (row.title, row.composers)).collect()
}
