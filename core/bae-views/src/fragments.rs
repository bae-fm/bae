//! The library views' rows: one fragment for each listing table and one for
//! the track search entries, each with every column of its table. They give
//! the values the album grid, the artist list and an artist's page sort and
//! count by, and the generated column for each way of each sort, which an
//! index leads with. A read that orders by a fragment's columns orders by the
//! table's, so it walks the table's index.
//!
//! The tables and the triggers that keep them are `album/listing.sql`,
//! `artist.sql`,
//! `composer.sql` and `search.sql`. Library search's fragments over the search
//! tables are [`crate::album_search`]'s `ArtistsFound` and `AlbumsFound`,
//! [`crate::album::search_albums`]' `AlbumsFoundByTitle`, and library
//! search's `TracksFoundByTitle` and `WorksFoundByTitle`.

// Each album the library shows (`album_listing`): its title's sort key in the
// device's language, its year, when it was added, and the sort key and ids of
// the artists its credits show, in credit order, both NULL for an album with
// no credits. Each `sort_` column is one way of one of the grid's sorts,
// ascending and never NULL: `_back` runs its field descending, `sort_artist`
// joins the credit key and ids into one text, empty for an album with no
// credits, and `sort_year` puts an unknown year after every year.
coven::fragment!(
    AlbumListing complete,
    r#"
    SELECT listing.album_id, listing.title_sort_key, listing.year, listing.created_at,
           listing.credit_sort_key, listing.credit_person_ids, listing.sort_title_back,
           listing.sort_artist, listing.sort_artist_back, listing.sort_year,
           listing.sort_year_back, listing.sort_added_back
    FROM album_listing AS listing
"#
);

// Each album the library shows with each artist its credits show, once
// however many credits name that artist (`album_person_link`): the sort key
// of the artist's sort name (else name), and the album's title key, year and
// date added from its `AlbumListing` row. `sort_artist` joins the artist's
// key and id into one text, and the other `sort_` columns are those of
// `AlbumListing`. An artist's albums run in its page's order by `person_id`,
// `sort_year`, `title_sort_key` and `album_id`, which an index holds.
coven::fragment!(
    AlbumPersonLink complete,
    r#"
    SELECT link.person_id, link.album_id, link.artist_sort_key, link.title_sort_key, link.year,
           link.created_at, link.sort_artist, link.sort_artist_back, link.sort_title_back,
           link.sort_year, link.sort_year_back, link.sort_added_back
    FROM album_person_link AS link
"#
);

// Each release the Storage Manager lists (`release_listing`): its album's title
// key and credit key, its media, when it was added, the year it shows, its files' count and size,
// whether they are stored, how many are pinned, whether each is, and how many wait in this
// device's upload queue, whether coven has a download of it on this device waiting
// or running, or one that failed, whether its move failed, and where it sorts by storage. Each `sort_`
// column is one way of one of the list's sorts, which an index leads with:
// `_back` runs its field descending.
coven::fragment!(
    ReleaseListing complete,
    r#"
    SELECT listing.release_id, listing.album_id, listing.album_title_sort_key,
           listing.credit_sort_key, listing.credit_person_ids, listing.media_empty,
           listing.media_key, listing.created_at, listing.shown_year, listing.shown_year_back,
           listing.file_count, listing.total_size,
           listing.stored, listing.pinned_count, listing.pinned_whole, listing.queued_count,
           listing.download_queued, listing.download_failed, listing.move_failed,
           listing.storage_order, listing.sort_title_back, listing.sort_artist,
           listing.sort_artist_back, listing.sort_media, listing.sort_media_back,
           listing.sort_files_back, listing.sort_size_back, listing.sort_storage_back,
           listing.sort_added_back
    FROM release_listing AS listing
"#
);

/// Where a release's files are, as the Storage Manager sorts its rows by
/// storage, in that order: what the listing's `storage_order` numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StoragePlace {
    /// Its download to this device failed, or its move to the cloud did.
    Failed,
    /// Files of it wait in this device's upload queue.
    Uploading,
    /// coven has a download of it on this device, waiting or running.
    Pinning,
    OnOneDevice,
    /// Uploaded, every file pinned on this device.
    Pinned,
    /// Uploaded, and not wholly pinned on this device.
    InStorage,
}

impl StoragePlace {
    /// The place `storage_order` numbers, as `storage.sql`'s column works it
    /// out; `None` for a number it gives no place.
    pub fn of_storage_order(storage_order: i64) -> Option<Self> {
        Some(match storage_order {
            0 => Self::Failed,
            1 => Self::Uploading,
            2 => Self::Pinning,
            3 => Self::OnOneDevice,
            4 => Self::Pinned,
            5 => Self::InStorage,
            _ => return None,
        })
    }
}

// How many releases hold each value of `stored` and their files' total size
// (`storage_totals`): one row for the releases this device holds and one for
// the releases that are only in storage, which the totals' triggers keep.
coven::fragment!(
    StorageTotals complete,
    r#"
    SELECT held.stored, held.release_count, held.total_size
    FROM storage_totals AS held
"#
);

// Each artist the artist list shows (`artist_listing`), one an album the
// library shows credits: its name, its name's sort key in the device's
// language, the sort key of its sort name (else name), which orders the grid
// grouped by artist, and how many of those albums credit it. `sort_name_back`
// runs the name descending and `sort_albums_back` the count.
coven::fragment!(
    ArtistListing complete,
    r#"
    SELECT listing.person_id, listing.name, listing.name_sort_key,
           listing.sort_name_sort_key, listing.album_count, listing.sort_name_back,
           listing.sort_albums_back
    FROM artist_listing AS listing
"#
);

// Each artist the composer list shows (`composer_listing`): its name, its
// name's sort key in the device's language, and how many works, releases
// linked to those works and credits linked to no work it has. `sort_name_back`
// runs the name descending, `sort_works_back` and `sort_releases_back` the
// counts. The columns named after both counts sort by the one and then the
// other.
coven::fragment!(
    ComposerListing complete,
    r#"
    SELECT listing.person_id, listing.name, listing.name_sort_key, listing.work_count,
           listing.linked_release_count, listing.unlinked_credit_count, listing.sort_name_back,
           listing.sort_works_back, listing.sort_releases_back,
           listing.sort_works_releases, listing.sort_works_releases_back,
           listing.sort_works_back_releases, listing.sort_works_back_releases_back,
           listing.sort_releases_works, listing.sort_releases_works_back,
           listing.sort_releases_back_works, listing.sort_releases_back_works_back
    FROM composer_listing AS listing
"#
);

// Each track library search can find (`track_search_entry`), with its
// title's sort key in the device's language. A read that orders by the key,
// ties going by id, walks the table's title index.
coven::fragment!(
    TrackTitleEntry complete,
    r#"
    SELECT entry.track_id, entry.title_sort_key
    FROM track_search_entry AS entry
"#
);

// Every [`AlbumListing`] row, by title, ties going by id.
#[cfg(test)]
coven::read!(
    EveryAlbumListing,
    r#"
    SELECT listed.*
    FROM @crate::fragments::AlbumListing AS listed
    ORDER BY listed.title_sort_key, listed.album_id
"#
);

// Every [`AlbumListing`] row, by title descending, ties going by id.
#[cfg(test)]
coven::read!(
    EveryAlbumListingBack,
    r#"
    SELECT listed.*
    FROM @crate::fragments::AlbumListing AS listed
    ORDER BY listed.sort_title_back, listed.album_id
"#
);

// Every [`AlbumPersonLink`] row, each artist's albums in its page's order.
#[cfg(test)]
coven::read!(
    EveryAlbumPersonLink,
    r#"
    SELECT linked.*
    FROM @crate::fragments::AlbumPersonLink AS linked
    ORDER BY linked.person_id, linked.sort_year, linked.title_sort_key, linked.album_id
"#
);

// The albums of the page of the artist `person` shows as, in its order.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PersonAlbumIds(person: String) { album_id: String },
    r#"
    SELECT linked.album_id
    FROM @crate::fragments::AlbumPersonLink AS linked
    WHERE linked.person_id = (SELECT shown.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS shown
              WHERE shown.person_id = :person)
    ORDER BY linked.sort_year, linked.title_sort_key, linked.album_id
"#
);

// Every [`ArtistListing`] row, by name, ties going by id.
#[cfg(test)]
coven::read!(
    EveryArtistListing,
    r#"
    SELECT listed.*
    FROM @crate::fragments::ArtistListing AS listed
    ORDER BY listed.name_sort_key, listed.person_id
"#
);

// Every [`TrackTitleEntry`] row, by title, ties going by id.
#[cfg(test)]
coven::read!(
    EveryTrackTitleEntry,
    r#"
    SELECT entry.*
    FROM @crate::fragments::TrackTitleEntry AS entry
    ORDER BY entry.title_sort_key, entry.track_id
"#
);

#[cfg(any(test, feature = "test-utils"))]
impl crate::LibraryViews {
    /// The albums the *Albums* section of the page of `person_id` lists, in
    /// its order.
    pub async fn person_album_ids(
        &self,
        person_id: &str,
    ) -> Result<Vec<String>, bae_store::DbError> {
        let statement = PersonAlbumIdsParams { person: person_id.to_string() };
        Ok(self.store.read_rows(statement).await?.into_iter().map(|row| row.album_id).collect())
    }
}

#[cfg(test)]
#[path = "fragments_tests.rs"]
mod tests;
