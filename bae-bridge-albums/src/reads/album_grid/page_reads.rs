//! A page of the flat album grid. The read picks the page's albums by their
//! order alone, then reads the cards of the picked ones.

// A page of the flat grid, sorted first by `sort`.
coven::read!(
    FlatPage(
        sort: crate::reads::album_grid::order::SortCode,
        first: String,
        second: String,
        third: String,
        fourth: String,
        offset: i64,
        limit: i64,
    ),
    r#"
    SELECT shown.*
    FROM (SELECT entry.{sort} AS key_0, entry.second AS key_1,
                  entry.second_back AS key_2, entry.third AS key_3,
                  entry.third_back AS key_4, entry.fourth AS key_5,
                  entry.fourth_back AS key_6, entry.album_id AS key_7
          FROM @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
          ORDER BY entry.{sort}, entry.second, entry.second_back,
                   entry.third, entry.third_back, entry.fourth,
                   entry.fourth_back, entry.album_id
          LIMIT :limit OFFSET :offset) AS picked
    CROSS JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS shown ON shown.summary_album_id = picked.key_7
    ORDER BY picked.key_0, picked.key_1, picked.key_2, picked.key_3,
             picked.key_4, picked.key_5, picked.key_6, picked.key_7
"#
);
