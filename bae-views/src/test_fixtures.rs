//! What tests of other crates read of the albums the library lists.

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
