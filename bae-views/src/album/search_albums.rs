//! The albums a search finds (§2.3), in the order of their titles.

// The albums that hold the search pattern `pattern`, each with its title's
// sort key, which its listing row holds. A read that takes them in title
// order, ties going by id, walks the listing's title index, tests each album
// against the albums the search finds, and stops at its limit, computing no
// key. `INDEXED BY` holds the walk to that index: left to choose, SQLite reads
// the albums the search finds by id and sorts them all. Every album holds a
// release (§2.1), so every album has a listing row.
coven::fragment!(
    AlbumsFoundByTitle complete(pattern: Option<String>) {
        searched_album_id: sql,
        searched_title_key: sql
    },
    r#"
    SELECT entry.album_id AS searched_album_id, entry.title_sort_key AS searched_title_key
    FROM album_listing AS entry INDEXED BY idx_album_listing_title
    WHERE entry.album_id IN (
        SELECT found.album_id
        FROM @crate::album_search::AlbumsFound(pattern: :pattern) AS found)
"#
);

// The albums a search for `pattern` lists: the first `cap` albums that hold
// it, in title order, ties going by id.
coven::fragment!(
    SearchedAlbums complete(pattern: Option<String>, cap: i64) {
        searched_album_id: sql,
        searched_title_key: sql
    },
    r#"
    SELECT titled.searched_album_id, titled.searched_title_key
    FROM @crate::album::search_albums::AlbumsFoundByTitle(pattern: :pattern) AS titled
    ORDER BY titled.searched_title_key, titled.searched_album_id
    LIMIT :cap
"#
);
