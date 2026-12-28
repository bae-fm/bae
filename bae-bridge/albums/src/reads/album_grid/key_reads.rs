//! The key of the row at a position of the album grid, or of its last row
//! when it ends before the position, flat or grouped by artist. An empty grid
//! has no row: SQLite reads its offset of -1 as 0. Each finds the first term of
//! the row at the position in that term's index, where the rows that tie on it
//! go by album id, then sorts those rows by the other terms.

// The key at a position of the flat grid, sorted first by `sort`.
coven::read!(
    FlatKeyAt(
        sort: crate::reads::album_grid::order::SortCode,
        first: String,
        second: String,
        third: String,
        fourth: String,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue,
        key_4: bae_store::list_windows::SortValue,
        key_5: bae_store::list_windows::SortValue,
        key_6: bae_store::list_windows::SortValue,
        key_7: bae_store::list_windows::SortValue
    },
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.album_id
        FROM @bae_views::fragments::AlbumListing AS placed
        ORDER BY placed.{sort}, placed.album_id
        LIMIT 1 OFFSET min(:position, (SELECT COUNT(*) FROM @bae_views::fragments::AlbumListing AS counted) - 1))
    SELECT entry.{sort} AS key_0, entry.second AS key_1,
           entry.second_back AS key_2, entry.third AS key_3,
           entry.third_back AS key_4, entry.fourth AS key_5,
           entry.fourth_back AS key_6, entry.album_id AS key_7
    FROM @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    WHERE entry.{sort} >= (SELECT start.term FROM start)
    ORDER BY entry.{sort}, entry.second, entry.second_back,
             entry.third, entry.third_back, entry.fourth,
             entry.fourth_back, entry.album_id
    LIMIT 1 OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::AlbumListing AS tied ON tied.{sort} = start.term AND tied.album_id < start.album_id)
"#
);

// The key at a position of the grid grouped by artist, sorted first by the
// artists `sort` names.
coven::read!(
    GroupedKeyAt(
        sort: crate::reads::album_grid::order::GroupedSort,
        first: String,
        second: String,
        third: String,
        fourth: String,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue,
        key_4: bae_store::list_windows::SortValue,
        key_5: bae_store::list_windows::SortValue,
        key_6: bae_store::list_windows::SortValue,
        key_7: bae_store::list_windows::SortValue
    },
    r#"
    WITH start AS MATERIALIZED (
        SELECT placed.{sort} AS term, placed.album_id
        FROM @bae_views::fragments::AlbumPersonLink AS placed
        ORDER BY placed.{sort}, placed.album_id
        LIMIT 1 OFFSET min(:position, (SELECT COUNT(*) FROM @bae_views::fragments::AlbumPersonLink AS counted) - 1))
    SELECT entry.{sort} AS key_0, entry.second AS key_1,
           entry.second_back AS key_2, entry.third AS key_3,
           entry.third_back AS key_4, entry.fourth AS key_5,
           entry.fourth_back AS key_6, entry.album_id AS key_7
    FROM @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    WHERE entry.{sort} >= (SELECT start.term FROM start)
    ORDER BY entry.{sort}, entry.second, entry.second_back,
             entry.third, entry.third_back, entry.fourth,
             entry.fourth_back, entry.album_id
    LIMIT 1 OFFSET (SELECT COUNT(*) FROM start
                     CROSS JOIN @bae_views::fragments::AlbumPersonLink AS tied ON tied.{sort} = start.term AND tied.album_id < start.album_id)
"#
);
