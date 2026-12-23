//! The album grid's window, flat or grouped by artist. The sort it sorts by
//! first is a choice, which picks the column the read orders by first, and
//! the sorts after it are parameters. Each is the grid's rows from the
//! window's first key on, in the order's terms, each row with its key and its
//! album's card; grouped by artist, with the album's other credits too. Each
//! row also says which of the cards the screen asked about it is.

// The cards of `cards`, a JSON array, each with its place among them. A card
// of the grid grouped by artist is an album in an artist's section; a card of
// the flat grid has no section.
coven::fragment!(
    RequestedCards(cards: String) { place: sql, album_id: sql, section_id: sql },
    r#"
    SELECT requested.key AS place,
           requested.value ->> 'album_id' AS album_id,
           requested.value ->> 'section_id' AS section_id
    FROM json_each(:cards) AS requested
"#
);

// The window of the flat grid, sorted first by `sort`.
coven::read!(
    FlatWindow(
        sort: crate::reads::album_grid::order::SortCode,
        first: String,
        second: String,
        third: String,
        fourth: String,
        limit: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue,
        key_4: bae_store::list_windows::SortValue,
        key_5: bae_store::list_windows::SortValue,
        key_6: bae_store::list_windows::SortValue,
        key_7: bae_store::list_windows::SortValue,
        cards: String
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue,
        key_4: bae_store::list_windows::SortValue,
        key_5: bae_store::list_windows::SortValue,
        key_6: bae_store::list_windows::SortValue,
        key_7: bae_store::list_windows::SortValue,
        detail_card: Option<u64>
    },
    r#"
    SELECT entry.{sort} AS key_0, entry.second AS key_1,
           entry.second_back AS key_2, entry.third AS key_3,
           entry.third_back AS key_4, entry.fourth AS key_5,
           entry.fourth_back AS key_6, entry.album_id AS key_7,
           shown.*,
           (SELECT requested.place
            FROM @crate::reads::album_grid::window_reads::RequestedCards(cards: :cards)
                 AS requested
            WHERE requested.album_id = entry.album_id AND requested.section_id IS NULL
            ORDER BY requested.place
            LIMIT 1) AS detail_card
    FROM @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    CROSS JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS shown
            ON shown.summary_album_id = entry.album_id
    WHERE (entry.{sort}, entry.second, entry.second_back,
          entry.third, entry.third_back, entry.fourth,
          entry.fourth_back, entry.album_id)
          >= (:key_0, :key_1, :key_2, :key_3,
          :key_4, :key_5, :key_6, :key_7)
    ORDER BY entry.{sort}, entry.second, entry.second_back,
             entry.third, entry.third_back, entry.fourth,
             entry.fourth_back, entry.album_id
    LIMIT :limit
"#
);

// The window of the grid grouped by artist, sorted first by the artists
// `sort` names.
coven::read!(
    GroupedWindow(
        sort: crate::reads::album_grid::order::GroupedSort,
        first: String,
        second: String,
        third: String,
        fourth: String,
        limit: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue,
        key_4: bae_store::list_windows::SortValue,
        key_5: bae_store::list_windows::SortValue,
        key_6: bae_store::list_windows::SortValue,
        key_7: bae_store::list_windows::SortValue,
        cards: String
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue,
        key_4: bae_store::list_windows::SortValue,
        key_5: bae_store::list_windows::SortValue,
        key_6: bae_store::list_windows::SortValue,
        key_7: bae_store::list_windows::SortValue,
        detail_card: Option<u64>
    },
    r#"
    SELECT entry.{sort} AS key_0, entry.second AS key_1,
           entry.second_back AS key_2, entry.third AS key_3,
           entry.third_back AS key_4, entry.fourth AS key_5,
           entry.fourth_back AS key_6, entry.album_id AS key_7,
           shown.*,
           beside.*,
           (SELECT requested.place
            FROM @crate::reads::album_grid::window_reads::RequestedCards(cards: :cards)
                 AS requested
            WHERE requested.album_id = entry.album_id
              AND requested.section_id = entry.person_id
            ORDER BY requested.place
            LIMIT 1) AS detail_card
    FROM @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    CROSS JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS shown
            ON shown.summary_album_id = entry.album_id
    CROSS JOIN @bae_records::records::fragments::AlbumCreditsBeside AS beside
            ON beside.beside_album_id = entry.album_id
           AND beside.beside_person_id = entry.person_id
    WHERE (entry.{sort}, entry.second, entry.second_back,
          entry.third, entry.third_back, entry.fourth,
          entry.fourth_back, entry.album_id)
          >= (:key_0, :key_1, :key_2, :key_3,
          :key_4, :key_5, :key_6, :key_7)
    ORDER BY entry.{sort}, entry.second, entry.second_back,
             entry.third, entry.third_back, entry.fourth,
             entry.fourth_back, entry.album_id
    LIMIT :limit
"#
);
