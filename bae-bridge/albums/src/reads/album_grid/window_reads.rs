//! The album grid's window, flat or grouped by artist. The sort it sorts by
//! first is a choice, which picks the column the read orders by first, and
//! the sorts after it are parameters. Each is the grid's rows from the
//! window's first key on, in the order's terms, each row with its key and its
//! album's card; grouped by artist, with the album's other credits too. Each
//! row also says which of the cards the screen asked about it is: a JSON array
//! of their places among them. `entry` picks the window's rows before the read
//! joins their cards, so SQLite sorts the keys alone.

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
        marked_cards: json<Vec<usize>>
    },
    r#"
    SELECT entry.{sort} AS key_0, entry.second AS key_1,
           entry.second_back AS key_2, entry.third AS key_3,
           entry.third_back AS key_4, entry.fourth AS key_5,
           entry.fourth_back AS key_6, entry.album_id AS key_7,
           shown.*,
           (SELECT json_group_array(requested.place)
            FROM @crate::reads::album_grid::order_fragments::RequestedCards(cards: :cards)
                 AS requested
            WHERE requested.album_id = entry.album_id) AS marked_cards
    FROM (SELECT placed.{sort}, placed.second, placed.second_back, placed.third,
                 placed.third_back, placed.fourth, placed.fourth_back,
                 placed.album_id
          FROM @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
                   first: :first, second: :second, third: :third, fourth: :fourth) AS placed
          WHERE (placed.{sort}, placed.second, placed.second_back,
                placed.third, placed.third_back, placed.fourth,
                placed.fourth_back, placed.album_id)
                >= (:key_0, :key_1, :key_2, :key_3,
                :key_4, :key_5, :key_6, :key_7)
          ORDER BY placed.{sort}, placed.second, placed.second_back,
                   placed.third, placed.third_back, placed.fourth,
                   placed.fourth_back, placed.album_id
          LIMIT :limit) AS entry
    CROSS JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS shown
            ON shown.summary_album_id = entry.album_id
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
        marked_cards: json<Vec<usize>>,
        section_id: String
    },
    r#"
    SELECT entry.{sort} AS key_0, entry.second AS key_1,
           entry.second_back AS key_2, entry.third AS key_3,
           entry.third_back AS key_4, entry.fourth AS key_5,
           entry.fourth_back AS key_6, entry.album_id AS key_7,
           shown.*,
           beside.*,
           entry.person_id AS section_id,
           (SELECT json_group_array(requested.place)
            FROM @crate::reads::album_grid::order_fragments::RequestedGroupedCards(
                     cards: :cards, first: :first, second: :second, third: :third,
                     fourth: :fourth) AS requested
            WHERE requested.album_id = entry.album_id
              AND requested.section_id = entry.person_id) AS marked_cards
    FROM (SELECT placed.{sort}, placed.second, placed.second_back, placed.third,
                 placed.third_back, placed.fourth, placed.fourth_back, placed.person_id,
                 placed.album_id
          FROM @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
                   first: :first, second: :second, third: :third, fourth: :fourth) AS placed
          WHERE (placed.{sort}, placed.second, placed.second_back,
                placed.third, placed.third_back, placed.fourth,
                placed.fourth_back, placed.album_id)
                >= (:key_0, :key_1, :key_2, :key_3,
                :key_4, :key_5, :key_6, :key_7)
          ORDER BY placed.{sort}, placed.second, placed.second_back,
                   placed.third, placed.third_back, placed.fourth,
                   placed.fourth_back, placed.album_id
          LIMIT :limit) AS entry
    CROSS JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS shown
            ON shown.summary_album_id = entry.album_id
    CROSS JOIN @bae_records::records::fragments::AlbumCreditsBeside AS beside
            ON beside.beside_album_id = entry.album_id
           AND beside.beside_person_id = entry.person_id
    ORDER BY entry.{sort}, entry.second, entry.second_back,
             entry.third, entry.third_back, entry.fourth,
             entry.fourth_back, entry.album_id
    LIMIT :limit
"#
);
