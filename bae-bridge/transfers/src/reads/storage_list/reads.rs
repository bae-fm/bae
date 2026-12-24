//! What the Storage Manager reads beside its windows, counts and positions:
//! the releases between two of them, every release it lists and where it shows
//! a release.

// The releases the list under a sort, a filter and a search shows from the
// release `from` to the release `to`, both included, in its order; the one it
// shows when it shows only one of the two, and none when it shows neither.
coven::read!(
    StorageBetween(
        sort: crate::reads::storage_list::order::StorageLead,
        stored: Option<i64>,
        search: Option<String>,
        from: String,
        to: String,
    ) { release_id: String },
    r#"
    WITH ranked AS MATERIALIZED (
             SELECT entry.release_id,
                    ROW_NUMBER() OVER (
                        ORDER BY entry.{sort}, entry.album_title_sort_key,
                                 entry.created_at, entry.release_id) AS number
             FROM @bae_views::fragments::ReleaseListing AS entry
             WHERE (:stored IS NULL OR entry.stored = :stored)
               AND (:search IS NULL OR entry.album_id IN (
                        SELECT found.album_id
                        FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found))),
         ends AS (
             SELECT MIN(ranked.number) AS low, MAX(ranked.number) AS high
             FROM ranked WHERE ranked.release_id IN (:from, :to))
    SELECT ranked.release_id
    FROM ranked
    JOIN ends ON ranked.number BETWEEN ends.low AND ends.high
    ORDER BY ranked.number
"#
);

// Every release the list under a filter and a search shows.
coven::read!(
    StorageIds(stored: Option<i64>, search: Option<String>),
    r#"
    SELECT entry.release_id
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE (:stored IS NULL OR entry.stored = :stored)
      AND (:search IS NULL OR entry.album_id IN (
               SELECT found.album_id
               FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found))
"#
);

// Where the list under a sort, a filter and a search shows the release
// `release_id`; no row when it does not show it.
coven::read!(
    StorageReleasePosition(
        sort: crate::reads::storage_list::order::StorageLead,
        stored: Option<i64>,
        search: Option<String>,
        release_id: String,
    ) { position: u64 },
    r#"
    WITH ranked AS MATERIALIZED (
             SELECT entry.release_id,
                    ROW_NUMBER() OVER (
                        ORDER BY entry.{sort}, entry.album_title_sort_key,
                                 entry.created_at, entry.release_id) AS number
             FROM @bae_views::fragments::ReleaseListing AS entry
             WHERE (:stored IS NULL OR entry.stored = :stored)
               AND (:search IS NULL OR entry.album_id IN (
                        SELECT found.album_id
                        FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found)))
    SELECT ranked.number - 1 AS position
    FROM ranked
    WHERE ranked.release_id = :release_id
"#
);
