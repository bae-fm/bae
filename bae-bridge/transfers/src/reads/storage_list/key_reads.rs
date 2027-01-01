//! The key of the release at a position of the Storage Manager list, or of its
//! last row when it ends before the position, one compiled read for each sort,
//! of the whole list and of the Local or Uploaded one. An empty list has no
//! row: SQLite reads its offset of -1 as 0.

// The key at a position of the whole list sorted by album title ascending.
coven::read!(
    AllKeyAtTitle(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.album_title_sort_key AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.album_title_sort_key, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by album title descending.
coven::read!(
    AllKeyAtTitleBack(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_title_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.sort_title_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by artist ascending.
coven::read!(
    AllKeyAtArtist(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_artist AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.sort_artist, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by artist descending.
coven::read!(
    AllKeyAtArtistBack(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_artist_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.sort_artist_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by media ascending.
coven::read!(
    AllKeyAtMedia(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_media AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.sort_media, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by media descending.
coven::read!(
    AllKeyAtMediaBack(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_media_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.sort_media_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by file count ascending.
coven::read!(
    AllKeyAtFiles(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.file_count AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.file_count, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by file count descending.
coven::read!(
    AllKeyAtFilesBack(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_files_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.sort_files_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by size ascending.
coven::read!(
    AllKeyAtSize(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.total_size AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.total_size, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by size descending.
coven::read!(
    AllKeyAtSizeBack(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_size_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.sort_size_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by storage ascending.
coven::read!(
    AllKeyAtStorage(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.storage_order AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @crate::reads::storage_list::reads::StorageOrdered AS entry
    ORDER BY entry.storage_order, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by storage descending.
coven::read!(
    AllKeyAtStorageBack(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_storage_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @crate::reads::storage_list::reads::StorageOrdered AS entry
    ORDER BY entry.sort_storage_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by date added, oldest first.
coven::read!(
    AllKeyAtAdded(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.created_at AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.created_at, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the whole list sorted by date added, newest first.
coven::read!(
    AllKeyAtAddedBack(
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_added_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    ORDER BY entry.sort_added_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by album title ascending.
coven::read!(
    KeptKeyAtTitle(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.album_title_sort_key AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.album_title_sort_key, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by album title descending.
coven::read!(
    KeptKeyAtTitleBack(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_title_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_title_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by artist ascending.
coven::read!(
    KeptKeyAtArtist(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_artist AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_artist, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by artist descending.
coven::read!(
    KeptKeyAtArtistBack(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_artist_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_artist_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by media ascending.
coven::read!(
    KeptKeyAtMedia(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_media AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_media, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by media descending.
coven::read!(
    KeptKeyAtMediaBack(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_media_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_media_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by file count ascending.
coven::read!(
    KeptKeyAtFiles(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.file_count AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.file_count, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by file count descending.
coven::read!(
    KeptKeyAtFilesBack(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_files_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_files_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by size ascending.
coven::read!(
    KeptKeyAtSize(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.total_size AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.total_size, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by size descending.
coven::read!(
    KeptKeyAtSizeBack(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_size_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_size_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by storage ascending.
coven::read!(
    KeptKeyAtStorage(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.storage_order AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @crate::reads::storage_list::reads::StorageOrdered AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.storage_order, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by storage descending.
coven::read!(
    KeptKeyAtStorageBack(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_storage_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @crate::reads::storage_list::reads::StorageOrdered AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_storage_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by date added, oldest first.
coven::read!(
    KeptKeyAtAdded(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.created_at AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.created_at, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);

// The key at a position of the Local or Uploaded list sorted by date added, newest first.
coven::read!(
    KeptKeyAtAddedBack(
        stored: i64,
        position: i64
    ) {
        key_0: bae_store::list_windows::SortValue,
        key_1: bae_store::list_windows::SortValue,
        key_2: bae_store::list_windows::SortValue,
        key_3: bae_store::list_windows::SortValue
    },
    r#"
    SELECT entry.sort_added_back AS key_0, entry.album_title_sort_key AS key_1,
           entry.created_at AS key_2, entry.release_id AS key_3
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.stored = :stored
    ORDER BY entry.sort_added_back, entry.album_title_sort_key,
             entry.created_at, entry.release_id
    LIMIT 1 OFFSET min(:position,
        (SELECT COUNT(*) FROM @bae_views::fragments::ReleaseListing AS counted WHERE counted.stored = :stored) - 1)
"#
);
