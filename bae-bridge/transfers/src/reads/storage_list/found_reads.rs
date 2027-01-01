//! The window, the rows before a key and the key at a position of the Storage
//! Manager list a search narrows. Each reads the releases of the albums the
//! search finds, and takes the sort as a choice of the column it orders by. The
//! storage sorts have reads of their own (`found_storage_reads`).

// The window of the list a search narrows: the releases from the window's
// first key on, in the sort's order, each with its key and its row. `entry`
// picks the window's releases, so SQLite reads the rows of those alone.
coven::read!(
    FoundWindow(
        sort: crate::reads::storage_list::order::StorageLead,
        search: Option<String>,
        stored: Option<i64>,
        limit: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.{sort} AS key_0, entry.album_title_sort_key AS key_1, entry.created_at AS key_2,
           entry.release_id AS key_3,
           shown.*
    FROM (SELECT listed.{sort}, listed.album_title_sort_key, listed.created_at,
                 listed.release_id
          FROM @bae_views::fragments::ReleaseListing AS listed
          WHERE listed.album_id IN (
                    SELECT found.album_id
                    FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found)
            AND (:stored IS NULL OR listed.stored = :stored)
            AND (listed.{sort}, listed.album_title_sort_key, listed.created_at,
                 listed.release_id)
                >= (:key_0, :key_1, :key_2, :key_3)
          ORDER BY listed.{sort}, listed.album_title_sort_key, listed.created_at,
                   listed.release_id
          LIMIT :limit) AS entry
    CROSS JOIN @crate::reads::storage_row::StorageListRow AS shown
            ON shown.row_release_id = entry.release_id
    ORDER BY entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id
    LIMIT :limit
"#
);

// [`FoundWindow`] from the list's top.
coven::read!(
    FoundTop(
        sort: crate::reads::storage_list::order::StorageLead,
        search: Option<String>,
        stored: Option<i64>,
        limit: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.{sort} AS key_0, entry.album_title_sort_key AS key_1, entry.created_at AS key_2,
           entry.release_id AS key_3,
           shown.*
    FROM (SELECT listed.{sort}, listed.album_title_sort_key, listed.created_at,
                 listed.release_id
          FROM @bae_views::fragments::ReleaseListing AS listed
          WHERE listed.album_id IN (
                    SELECT found.album_id
                    FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found)
            AND (:stored IS NULL OR listed.stored = :stored)
          ORDER BY listed.{sort}, listed.album_title_sort_key, listed.created_at,
                   listed.release_id
          LIMIT :limit) AS entry
    CROSS JOIN @crate::reads::storage_row::StorageListRow AS shown
            ON shown.row_release_id = entry.release_id
    ORDER BY entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id
    LIMIT :limit
"#
);

// How many releases of the list a search narrows come before the row at a key.
coven::read!(
    FoundBefore(
        sort: crate::reads::storage_list::order::StorageLead,
        search: Option<String>,
        stored: Option<i64>,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.album_id IN (
                      SELECT found.album_id
                      FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found)
              AND (:stored IS NULL OR entry.stored = :stored)
              AND entry.{sort} < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.album_id IN (
                      SELECT found.album_id
                      FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found)
              AND (:stored IS NULL OR entry.stored = :stored)
              AND entry.{sort} = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The key at a position of the list a search narrows, or of its last row when
// it ends before it; no row for an empty list, since SQLite reads its offset
// of -1 as 0.
coven::read!(
    FoundKeyAt(sort: crate::reads::storage_list::order::StorageLead, search: Option<String>, stored: Option<i64>, position: i64) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.{sort} AS key_0, entry.album_title_sort_key AS key_1, entry.created_at AS key_2,
           entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.album_id IN (
              SELECT found.album_id
              FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found)
      AND (:stored IS NULL OR entry.stored = :stored)
    ORDER BY entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position, (
        SELECT COUNT(*)
        FROM @bae_views::fragments::ReleaseListing AS counted
        WHERE counted.album_id IN (
                  SELECT found.album_id
                  FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found)
          AND (:stored IS NULL OR counted.stored = :stored)) - 1)
"#
);

// How many releases a search finds under a filter or none, and their files'
// total size.
coven::read!(
    FoundTotals(search: Option<String>, stored: Option<i64>) { found: u64, total_size: u64 },
    r#"
    SELECT COUNT(*) AS found, COALESCE(SUM(entry.total_size), 0) AS total_size
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.album_id IN (
              SELECT matched.album_id
              FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS matched)
      AND (:stored IS NULL OR entry.stored = :stored)
"#
);
