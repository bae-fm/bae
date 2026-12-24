//! What the Storage Manager reads beside its windows, counts and positions:
//! the releases between two of them, every release it lists, the release an
//! arrow key picks and where it shows a release.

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

// The release an arrow key picks in the list under a sort, a filter and a
// search, and where the list shows it. The key starts at the last of
// `release_ids` (a JSON array) in the list's order going down, and at the
// first of them going `upward`, and picks the next release past that one, or
// that one when the list shows none past it. When the list shows none of
// `release_ids`, the key picks the first release at or past the position
// `top`.
//
// The rows are the releases from the release `anchor` to the one picked, in
// the list's order, or the one picked alone when the list does not show
// `anchor`. When the list shows `anchor` and the one release of `release_ids`,
// and that release is outside those rows, its row comes too, marked
// `left_behind`. No rows when there is no release to pick.
coven::read!(
    StorageBeside(
        sort: crate::reads::storage_list::order::StorageLead,
        stored: Option<i64>,
        search: Option<String>,
        release_ids: String,
        anchor: Option<String>,
        top: i64,
        upward: bool,
    ) { release_id: String, position: u64, is_picked: bool, left_behind: bool },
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
             FROM ranked
             WHERE ranked.release_id IN (SELECT asked.value FROM json_each(:release_ids) AS asked)),
         picked(number) AS (
             SELECT ranked.number
             FROM ranked
             CROSS JOIN ends
             WHERE CASE WHEN ends.low IS NULL THEN ranked.number > :top
                        WHEN :upward THEN ranked.number <= ends.low
                        ELSE ranked.number >= ends.high END
             ORDER BY ends.low IS NOT NULL AND ranked.number = iif(:upward, ends.low, ends.high),
                      iif(ends.low IS NOT NULL AND :upward, -ranked.number, ranked.number)
             LIMIT 1),
         anchored(number) AS (
             SELECT ranked.number FROM ranked WHERE ranked.release_id = :anchor),
         span(low, high) AS (
             SELECT min(picked.number, coalesce(anchored.number, picked.number)),
                    max(picked.number, coalesce(anchored.number, picked.number))
             FROM picked
             LEFT JOIN anchored),
         behind(number) AS (
             SELECT ends.low
             FROM ends
             CROSS JOIN span
             CROSS JOIN anchored
             WHERE ends.low = ends.high AND ends.low NOT BETWEEN span.low AND span.high)
    SELECT ranked.release_id, ranked.number - 1 AS position,
           ranked.number = picked.number AS is_picked,
           ranked.number IS behind.number AS left_behind
    FROM ranked
    CROSS JOIN picked
    CROSS JOIN span
    LEFT JOIN behind
    WHERE ranked.number BETWEEN span.low AND span.high OR ranked.number = behind.number
    ORDER BY ranked.number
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
