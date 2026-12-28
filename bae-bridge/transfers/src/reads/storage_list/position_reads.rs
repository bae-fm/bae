//! How many releases of the Storage Manager list come before the row at a
//! key, one compiled read for each sort, of the whole list and of the Local or
//! Uploaded one, over the terms its window reads.

// The rows before a key in the whole list sorted by album title ascending.
coven::read!(
    AllBeforeTitle(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.album_title_sort_key < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.album_title_sort_key = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by album title descending.
coven::read!(
    AllBeforeTitleBack(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_title_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_title_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by artist ascending.
coven::read!(
    AllBeforeArtist(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_artist < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_artist = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by artist descending.
coven::read!(
    AllBeforeArtistBack(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_artist_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_artist_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by media ascending.
coven::read!(
    AllBeforeMedia(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_media < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_media = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by media descending.
coven::read!(
    AllBeforeMediaBack(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_media_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_media_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by file count ascending.
coven::read!(
    AllBeforeFiles(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.file_count < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.file_count = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by file count descending.
coven::read!(
    AllBeforeFilesBack(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_files_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_files_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by size ascending.
coven::read!(
    AllBeforeSize(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.total_size < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.total_size = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by size descending.
coven::read!(
    AllBeforeSizeBack(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_size_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_size_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by storage ascending.
coven::read!(
    AllBeforeStorage(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.storage_order < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.storage_order = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by storage descending.
coven::read!(
    AllBeforeStorageBack(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_storage_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_storage_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by date added, oldest first.
coven::read!(
    AllBeforeAdded(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.created_at < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.created_at = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the whole list sorted by date added, newest first.
coven::read!(
    AllBeforeAddedBack(
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_added_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.sort_added_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by album title ascending.
coven::read!(
    KeptBeforeTitle(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.album_title_sort_key < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.album_title_sort_key = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by album title descending.
coven::read!(
    KeptBeforeTitleBack(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_title_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_title_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by artist ascending.
coven::read!(
    KeptBeforeArtist(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_artist < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_artist = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by artist descending.
coven::read!(
    KeptBeforeArtistBack(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_artist_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_artist_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by media ascending.
coven::read!(
    KeptBeforeMedia(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_media < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_media = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by media descending.
coven::read!(
    KeptBeforeMediaBack(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_media_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_media_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by file count ascending.
coven::read!(
    KeptBeforeFiles(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.file_count < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.file_count = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by file count descending.
coven::read!(
    KeptBeforeFilesBack(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_files_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_files_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by size ascending.
coven::read!(
    KeptBeforeSize(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.total_size < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.total_size = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by size descending.
coven::read!(
    KeptBeforeSizeBack(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_size_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_size_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by storage ascending.
coven::read!(
    KeptBeforeStorage(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.storage_order < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.storage_order = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by storage descending.
coven::read!(
    KeptBeforeStorageBack(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_storage_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_storage_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by date added, oldest first.
coven::read!(
    KeptBeforeAdded(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.created_at < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.created_at = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);

// The rows before a key in the Local or Uploaded list sorted by date added, newest first.
coven::read!(
    KeptBeforeAddedBack(
        stored: i64,
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    ) {
        rows_before: u64
    },
    r#"
    SELECT (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_added_back < :key_0)
         + (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS entry
            WHERE entry.stored = :stored
              AND entry.sort_added_back = :key_0
              AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                  < (:key_1, :key_2, :key_3)) AS rows_before
"#
);
