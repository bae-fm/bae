//! What the Storage Manager reads beside its windows, counts and positions:
//! the releases between two of them, every release it lists and where it shows
//! a release. A read that starts from a release compares the list's rows with
//! that release's, first in the index of the sort's term, so it numbers no
//! release it doesn't return.

// Each release that the Storage Manager lists, with each value that it sorts
// by. A release with an original that this computer, which keeps the library,
// can't read sorts by storage with the failures, first. `release_listing` can't
// hold that, since bae knows such originals only while the library is open. No
// index has these two storage orders: [`StorageOrdered`] gives the whole list in
// them.
coven::fragment!(
    SortedRelease {
        release_id: String,
        album_id: sql,
        album_title_sort_key: sql,
        created_at: sql,
        stored: sql,
        total_size: sql,
        file_count: sql,
        sort_title_back: sql,
        sort_artist: sql,
        sort_artist_back: sql,
        sort_media: sql,
        sort_media_back: sql,
        sort_files_back: sql,
        sort_size_back: sql,
        sort_added_back: sql,
        storage_order: i64,
        sort_storage_back: i64,
    },
    r#"
    SELECT listing.release_id, listing.album_id, listing.album_title_sort_key,
           listing.created_at, listing.stored, listing.total_size, listing.file_count,
           listing.sort_title_back, listing.sort_artist, listing.sort_artist_back,
           listing.sort_media, listing.sort_media_back, listing.sort_files_back,
           listing.sort_size_back, listing.sort_added_back,
           CASE WHEN listing.release_id IN (
                    SELECT lost.release_id
                    FROM @bae_records::unavailable_originals::UnavailableRelease AS lost)
                THEN 0 ELSE listing.storage_order END AS storage_order,
           CASE WHEN listing.release_id IN (
                    SELECT lost.release_id
                    FROM @bae_records::unavailable_originals::UnavailableRelease AS lost)
                THEN 0 ELSE listing.sort_storage_back END AS sort_storage_back
    FROM @bae_views::fragments::ReleaseListing AS listing
"#
);

// The list's releases with their two storage orders, as [`SortedRelease`] has
// them, for a read of the whole list in one of them. The releases whose
// originals can't be read are few and come from those originals. The others
// come from the listing, whose index has them in order, so that a window reads
// the releases that it shows. SQLite merges the two in an index's order only
// while each column has one type in both, so the zeros are integers as the
// listing's columns are.
coven::fragment!(
    StorageOrdered {
        release_id: String,
        album_id: sql,
        album_title_sort_key: sql,
        created_at: sql,
        stored: sql,
        storage_order: sql,
        sort_storage_back: sql,
    },
    r#"
    SELECT listing.release_id, listing.album_id, listing.album_title_sort_key,
           listing.created_at, listing.stored, listing.storage_order, listing.sort_storage_back
    FROM @bae_views::fragments::ReleaseListing AS listing
    WHERE listing.release_id NOT IN (
        SELECT lost.release_id
        FROM @bae_records::unavailable_originals::UnavailableRelease AS lost)
    UNION ALL
    SELECT listing.release_id, listing.album_id, listing.album_title_sort_key,
           listing.created_at, listing.stored,
           CAST(0 AS INTEGER) AS storage_order, CAST(0 AS INTEGER) AS sort_storage_back
    FROM @bae_records::unavailable_originals::UnavailableRelease AS lost
    CROSS JOIN @bae_views::fragments::ReleaseListing AS listing
            ON listing.release_id = lost.release_id
"#
);

// The releases of the list under a filter and a search: those with the value
// `stored` of the Local or Uploaded filter, and those whose album the pattern
// `search` finds; NULL for either narrows nothing.
coven::fragment!(
    ListedReleases complete (stored: Option<i64>, search: Option<String>),
    r#"
    SELECT listed.*
    FROM @crate::reads::storage_list::reads::SortedRelease AS listed
    WHERE (:stored IS NULL OR listed.stored = :stored)
      AND (:search IS NULL OR listed.album_id IN (
               SELECT found.album_id
               FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found))
"#
);

// [`ListedReleases`], from the list in its two storage orders.
#[cfg(desktop)]
coven::fragment!(
    ListedByStorage complete (stored: Option<i64>, search: Option<String>),
    r#"
    SELECT listed.*
    FROM @crate::reads::storage_list::reads::StorageOrdered AS listed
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
