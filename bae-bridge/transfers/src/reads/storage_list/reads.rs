//! What the Storage Manager reads beside its windows, counts and positions:
//! the releases between two of them, every release it lists and where it shows
//! a release. A read that starts from a release compares the list's rows with
//! that release's, first in the index of the sort's term, so it numbers no
//! release it doesn't return.

// The releases of the list under a filter and a search: those with the value
// `stored` of the Local or Uploaded filter, and those whose album the pattern
// `search` finds; NULL for either narrows nothing.
coven::fragment!(
    ListedReleases complete (stored: Option<i64>, search: Option<String>),
    r#"
    SELECT listed.*
    FROM @bae_views::fragments::ReleaseListing AS listed
    WHERE (:stored IS NULL OR listed.stored = :stored)
      AND (:search IS NULL OR listed.album_id IN (
               SELECT found.album_id
               FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found))
"#
);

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
    WITH ends AS MATERIALIZED (
        SELECT entry.{sort} AS lead, entry.album_title_sort_key, entry.created_at,
               entry.release_id,
               COUNT(*) OVER () AS count,
               ROW_NUMBER() OVER (
                   ORDER BY entry.{sort}, entry.album_title_sort_key,
                            entry.created_at, entry.release_id) AS number
        FROM @crate::reads::storage_list::reads::ListedReleases(
                 stored: :stored, search: :search) AS entry
        WHERE entry.release_id IN (:from, :to))
    SELECT entry.release_id
    FROM ends AS low
    CROSS JOIN ends AS high
    CROSS JOIN @crate::reads::storage_list::reads::ListedReleases(
             stored: :stored, search: :search) AS entry
    WHERE low.number = 1 AND high.number = high.count
      AND entry.{sort} >= low.lead AND entry.{sort} <= high.lead
      AND (entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id)
          >= (low.lead, low.album_title_sort_key,
               low.created_at, low.release_id)
      AND (entry.{sort}, entry.album_title_sort_key, entry.created_at, entry.release_id)
          <= (high.lead, high.album_title_sort_key,
               high.created_at, high.release_id)
    ORDER BY entry.{sort}, entry.album_title_sort_key,
             entry.created_at, entry.release_id
"#
);

// Every release the list under a filter and a search shows.
coven::read!(
    StorageIds(stored: Option<i64>, search: Option<String>),
    r#"
    SELECT entry.release_id
    FROM @crate::reads::storage_list::reads::ListedReleases(
             stored: :stored, search: :search) AS entry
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
    SELECT (SELECT COUNT(*) FROM @crate::reads::storage_list::reads::ListedReleases(
                             stored: :stored, search: :search) AS entry
                    WHERE entry.{sort} < at.{sort})
                 + (SELECT COUNT(*) FROM @crate::reads::storage_list::reads::ListedReleases(
                             stored: :stored, search: :search) AS entry
                    WHERE entry.{sort} = at.{sort}
                      AND (entry.album_title_sort_key, entry.created_at, entry.release_id)
                          < (at.album_title_sort_key, at.created_at, at.release_id)) AS position
    FROM @crate::reads::storage_list::reads::ListedReleases(
             stored: :stored, search: :search) AS at
    WHERE at.release_id = :release_id
"#
);
