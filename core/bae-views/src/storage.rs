//! The Storage Manager's listing of releases: the table of its rows
//! (`storage.sql`) and the triggers that keep it, whose tests this module
//! holds. The apps' interface reads the list through `ReleaseListing`.

// Each release's listing row's counts as it copies them from its storage row,
// which other domains' tests compare to that row.
#[cfg(any(test, feature = "test-utils"))]
coven::fragment!(
    ListedStorageCounts complete,
    r#"
    SELECT listing.release_id, listing.file_count, listing.pinned_count, listing.queued_count
    FROM release_listing AS listing
"#
);

// For each of the album `album`'s release listing rows, whether its title key
// is the key of `title` in the language this device orders names in.
#[cfg(test)]
coven::read!(
    ListingTitleKeyIs(album: String, title: String) { current: bool },
    r#"
    SELECT listing.album_title_sort_key = bae_name_key(:title, sort.language) AS current
    FROM release_listing AS listing
    JOIN @bae_records::records::name_sort::NameSortLanguage AS sort ON 1
    WHERE listing.album_id = :album
"#
);

// The album the release `release`'s listing row names, none while it has no
// row.
#[cfg(test)]
coven::read!(
    ListedAlbum(release: String) { album_id: Option<String> },
    r#"
    SELECT (SELECT listing.album_id FROM release_listing AS listing
            WHERE listing.release_id = :release) AS album_id
"#
);

// The year the release `release`'s listing row shows.
#[cfg(test)]
coven::read!(
    ListedYear(release: String) { shown_year: Option<i64> },
    r#"
    SELECT listing.shown_year
    FROM release_listing AS listing
    WHERE listing.release_id = :release
"#
);

// The release `release`'s listing row's media columns.
#[cfg(test)]
coven::read!(
    ListedMedia(release: String) { media_empty: bool },
    r#"
    SELECT listing.media_empty, listing.media_key
    FROM release_listing AS listing
    WHERE listing.release_id = :release
"#
);

#[cfg(test)]
#[path = "storage_tests.rs"]
mod tests;
