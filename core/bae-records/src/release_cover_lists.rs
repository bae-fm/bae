//! The pictures the catalogs offered each release the last time this device
//! fetched them: the `release_cover_fetch` and `release_cover_entry` tables
//! of `release_cover_lists.sql`. A fetch replaces a release's list whole, and
//! a release's gallery reads it through the fragments below.

use bae_catalogs::remote_image::RemoteCover;
use bae_store::{DbError, Store, WriteStatements as _};

/// The lists of the pictures each release's catalogs offered, over the store:
/// the one owner of the `release_cover_fetch` and `release_cover_entry` tables.
#[derive(Clone)]
pub struct ReleaseCoverLists {
    /// The store every read and write of the lists runs through.
    store: Store,
}

impl ReleaseCoverLists {
    pub fn new(store: Store) -> Self {
        Self { store }
    }
}

/// How many releases keep the pictures their catalogs offered.
const KEPT_COVER_LISTS: i64 = 100;

// Each release this device fetched a list for: whether a catalog links it.
coven::fragment!(
    ReleaseCoverFetch complete,
    r#"
    SELECT fetched.release_id, fetched.linked
    FROM release_cover_fetch AS fetched
"#
);

// Each picture a fetch stored for a release: its place in the order offered,
// its catalog and the stored `RemoteCover` as JSON.
coven::fragment!(
    ReleaseCoverEntry complete,
    r#"
    SELECT entry.release_id, entry.position, entry.source, entry.cover
    FROM release_cover_entry AS entry
"#
);

// The catalogs whose pictures a list can hold: the catalogs that answer
// lookups, as the entries' `source` column allows.
coven::fragment!(
    CoverListCatalogs complete { catalog: String },
    r#"
    SELECT 'musicbrainz' AS catalog
    UNION ALL SELECT 'discogs'
"#
);

// The answer the last fetch stored for the release `:release`: whether a
// catalog links it; no row before any fetch.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ReleaseCoverAnswer(release: String) { linked: bool },
    r#"
    SELECT fetched.linked
    FROM @crate::release_cover_lists::ReleaseCoverFetch AS fetched
    WHERE fetched.release_id = :release
"#
);

// The pictures the last fetch stored for the release `:release`, in the order
// offered.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ReleaseCoversOffered(release: String) { cover: String },
    r#"
    SELECT entry.cover
    FROM @crate::release_cover_lists::ReleaseCoverEntry AS entry
    WHERE entry.release_id = :release
    ORDER BY entry.position
"#
);

coven::write!(
    DeleteReleaseCoverFetch(release: &'p str),
    r#"DELETE FROM release_cover_fetch WHERE release_id = :release"#
);

coven::write!(
    InsertReleaseCoverFetch(release: &'p str, linked: bool),
    r#"
    INSERT INTO release_cover_fetch (release_id, linked, opened)
    VALUES (:release, :linked,
            (SELECT COALESCE(MAX(opened.opened), 0) + 1 FROM release_cover_fetch AS opened))
"#
);

// A gallery of the release opened: its list, when it has one, is the one
// opened last.
coven::write!(
    MarkReleaseCoversOpened(release: &'p str),
    r#"
    UPDATE release_cover_fetch
    SET opened = (SELECT COALESCE(MAX(opened.opened), 0) + 1 FROM release_cover_fetch AS opened)
    WHERE release_id = :release
"#
);

// Delete the lists of every release but the `kept` opened last; their entries
// go with them.
coven::write!(
    DeleteLeastRecentlyOpenedReleaseCovers(kept: i64),
    r#"
    DELETE FROM release_cover_fetch
    WHERE release_id IN (
        SELECT fetched.release_id FROM release_cover_fetch AS fetched
        ORDER BY fetched.opened DESC
        LIMIT -1 OFFSET :kept)
"#
);

coven::write!(
    InsertReleaseCoverEntry(release: &'p str, position: i64, source: &'static str, cover: &'p str),
    r#"
    INSERT INTO release_cover_entry (release_id, position, source, cover)
    VALUES (:release, :position, :source, :cover)
"#
);

// How many fetches and entries the tables keep for the release `:release`.
#[cfg(test)]
coven::read!(
    ReleaseCoverRows(release: String) { fetches: i64, entries: i64 },
    r#"
    SELECT (SELECT COUNT(*) FROM release_cover_fetch AS fetched
            WHERE fetched.release_id = :release) AS fetches,
        (SELECT COUNT(*) FROM release_cover_entry AS entry
         WHERE entry.release_id = :release) AS entries
"#
);

// Every release that keeps a fetched list.
#[cfg(test)]
coven::read!(
    FetchedReleases { release: String },
    r#"
    SELECT fetched.release_id AS release FROM release_cover_fetch AS fetched
"#
);

impl ReleaseCoverLists {
    /// Record that a gallery of the release opened, which makes the list it
    /// keeps, if any, the one opened last.
    pub async fn mark_opened(&self, release_id: &str) -> Result<(), DbError> {
        let release_id = release_id.to_string();
        self.store
            .write(move |sql| {
                sql.run(&MarkReleaseCoversOpenedParams { release: &release_id })?;
                Ok(())
            })
            .await
    }

    /// Store what the catalogs offered `release_id`'s gallery, in the order
    /// offered, in place of what the last fetch stored; `None` when the
    /// release names no catalog release. The release is then the one opened
    /// last, and the lists of all but the 100 releases opened last go in the
    /// same write.
    pub async fn replace(
        &self,
        release_id: &str,
        covers: Option<Vec<RemoteCover>>,
    ) -> Result<(), DbError> {
        let release_id = release_id.to_string();
        self.store
            .write(move |sql| {
                sql.run(&DeleteReleaseCoverFetchParams { release: &release_id })?;
                sql.run(&InsertReleaseCoverFetchParams {
                    release: &release_id,
                    linked: covers.is_some(),
                })?;
                for (position, cover) in covers.iter().flatten().enumerate() {
                    sql.run(&InsertReleaseCoverEntryParams {
                        release: &release_id,
                        position: position as i64,
                        source: cover.source.catalog().as_str(),
                        cover: &serde_json::to_string(cover)
                            .map_err(|error| DbError::encode("a gallery cover", error))?,
                    })?;
                }
                sql.run(&DeleteLeastRecentlyOpenedReleaseCoversParams { kept: KEPT_COVER_LISTS })?;
                Ok(())
            })
            .await
    }

    /// What the last fetch stored for `release_id`: whether a catalog links
    /// it, or `None` before any fetch.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn fetched(&self, release_id: &str) -> Result<Option<bool>, DbError> {
        let release_id = release_id.to_string();
        self.store
            .read(move |sql| {
                let row = bae_store::statement_optional(
                    &sql,
                    &ReleaseCoverAnswerParams { release: release_id },
                )?;
                Ok(row.map(|row| row.linked))
            })
            .await
    }

    /// The pictures the last fetch stored for `release_id`, in the order
    /// offered.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn offered(&self, release_id: &str) -> Result<Vec<RemoteCover>, DbError> {
        let release = release_id.to_string();
        self.store
            .read(move |sql| {
                bae_store::statement_rows(&sql, &ReleaseCoversOfferedParams { release })?
                    .into_iter()
                    .map(|row| {
                        serde_json::from_str(&row.cover).map_err(|error| {
                            DbError::unreadable_json("an offered cover", &row.cover, error)
                        })
                    })
                    .collect()
            })
            .await
    }
}

#[cfg(test)]
#[path = "release_cover_lists_tests.rs"]
mod tests;
