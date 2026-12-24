//! How many rows of the album grid come before the row at a key, flat or
//! grouped by artist, over the terms its window reads.

// The rows before a key in the flat grid, sorted first by `sort`.
coven::read!(
    FlatBefore(
        sort: crate::reads::album_grid::order::SortCode,
        first: String,
        second: String,
        third: String,
        fourth: String,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue,
        key_4: bae_store::list_windows::SortValue,
        key_5: bae_store::list_windows::SortValue,
        key_6: bae_store::list_windows::SortValue,
        key_7: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT COUNT(*) AS rows_before
    FROM @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    WHERE (entry.{sort}, entry.second, entry.second_back,
          entry.third, entry.third_back, entry.fourth,
          entry.fourth_back, entry.album_id)
          < (:key_0, :key_1, :key_2, :key_3,
          :key_4, :key_5, :key_6, :key_7)
"#
);

// The rows before a key in the grid grouped by artist, sorted first by the
// artists `sort` names, and those of them before the group of the key's
// artist. The sort by artists gives each artist one value.
coven::read!(
    GroupedBefore(
        sort: crate::reads::album_grid::order::GroupedSort,
        first: String,
        second: String,
        third: String,
        fourth: String,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue,
        key_4: bae_store::list_windows::SortValue,
        key_5: bae_store::list_windows::SortValue,
        key_6: bae_store::list_windows::SortValue,
        key_7: bae_store::list_windows::SortValue
    ) {
        rows_before: u64,
        group_start: u64
    },
    r#"
    SELECT COUNT(*) AS rows_before,
           COUNT(*) FILTER (WHERE entry.{sort} < :key_0) AS group_start
    FROM @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    WHERE (entry.{sort}, entry.second, entry.second_back,
          entry.third, entry.third_back, entry.fourth,
          entry.fourth_back, entry.album_id)
          < (:key_0, :key_1, :key_2, :key_3,
          :key_4, :key_5, :key_6, :key_7)
"#
);
