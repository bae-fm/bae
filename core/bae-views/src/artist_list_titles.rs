//! The title sort keys of the albums and works of the catalogs' lists, kept
//! by triggers on their rows (`artist_list_titles.sql`).

// Each listed item's title sort key, by the list it is on.
coven::fragment!(
    ArtistListTitle { title_list: sql, title_artist: sql, title_item: sql, title_sort_key: sql },
    r#"
    SELECT title.list_key AS title_list, title.artist_key AS title_artist,
           title.item_key AS title_item, title.title_sort_key
    FROM artist_list_title AS title
"#
);
