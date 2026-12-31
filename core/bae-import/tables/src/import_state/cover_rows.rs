//! The candidate's cover choice: its row in `import_candidate_cover`, which
//! holds the bytes a remote one was fetched with, and the copies a catalog
//! serves of a remote one in `import_candidate_cover_copy`.
//! Its tables are `cover_rows.sql`, which every device's library holds.

use super::*;
use crate::downscaled_copies::copies_of;
use bae_catalogs::remote_image::{ArchiveCover, RemoteImageSet};
use bae_import_base::cover_art::{PickFetch, PreparedCover};
use bae_import_base::CoverSelection;
use bae_store::{statement_optional, WriteStatements as _};
use bae_util::content_type::ContentType;

/// What one cover selection names, as its row states it: the kind, and
/// whichever of the folder file, the embedded picture or the address and
/// catalog that kind carries.
struct CoverColumns<'a> {
    kind: &'static str,
    file_id: Option<&'a str>,
    embedded_hash: Option<&'a str>,
    url: Option<&'a str>,
    source: Option<&'a str>,
}

fn cover_columns(cover: &CoverSelection) -> CoverColumns<'_> {
    let none = CoverColumns {
        kind: "remote",
        file_id: None,
        embedded_hash: None,
        url: None,
        source: None,
    };
    match cover {
        CoverSelection::Local(file_id) => {
            CoverColumns { kind: "local", file_id: Some(file_id.as_str()), ..none }
        }
        CoverSelection::Embedded(hash) => {
            CoverColumns { kind: "embedded", embedded_hash: Some(hash.as_str()), ..none }
        }
        CoverSelection::Remote(image, source) => {
            CoverColumns { url: Some(image.url.as_str()), source: Some(source.as_str()), ..none }
        }
    }
}

coven::write!(
    DeleteCoverCopies(content_hash: &'p str),
    r#"
    DELETE FROM import_candidate_cover_copy WHERE content_hash = :content_hash
"#
);

coven::write!(
    UpsertCover(
        content_hash: &'p str,
        kind: &'static str,
        file_id: Option<&'p str>,
        embedded_hash: Option<&'p str>,
        url: Option<&'p str>,
        source: Option<&'p str>,
        content_type: Option<&'p str>,
        fetch_id: Option<&'p str>,
        entry: Option<String>,
        bytes: Option<&'p [u8]>,
    ),
    r#"
    INSERT INTO import_candidate_cover
        (content_hash, kind, file_id, embedded_hash, url, source, content_type, fetch_id, entry,
        bytes)
    VALUES (:content_hash, :kind, :file_id, :embedded_hash, :url, :source, :content_type,
        :fetch_id, :entry, :bytes)
    ON CONFLICT (content_hash) DO UPDATE SET
        kind = excluded.kind, file_id = excluded.file_id,
        embedded_hash = excluded.embedded_hash, url = excluded.url,
        source = excluded.source, content_type = excluded.content_type,
        fetch_id = excluded.fetch_id, entry = excluded.entry, bytes = excluded.bytes
"#
);

coven::write!(
    InsertCoverCopy(content_hash: &'p str, image_url: &'p str, max_edge: u32, url: &'p str),
    r#"
    INSERT INTO import_candidate_cover_copy (content_hash, image_url, max_edge, url)
    VALUES (:content_hash, :image_url, :max_edge, :url)
"#
);

coven::write!(
    DeleteCover(content_hash: &'p str),
    r#"
    DELETE FROM import_candidate_cover WHERE content_hash = :content_hash
"#
);

// Damage a test plants: a cover row stating whatever the test names, which
// the table's checks and the cover reads refuse.
#[cfg(any(test, feature = "test-utils"))]
coven::write!(
    PlantCoverRow(
        content_hash: &'p str,
        kind: &'p str,
        file_id: Option<&'p str>,
        embedded_hash: Option<&'p str>,
        url: Option<&'p str>,
        source: Option<&'p str>,
        content_type: Option<&'p str>,
        bytes: Option<&'p [u8]>,
    ),
    r#"
    INSERT INTO import_candidate_cover
        (content_hash, kind, file_id, embedded_hash, url, source, content_type, bytes)
    VALUES (:content_hash, :kind, :file_id, :embedded_hash, :url, :source, :content_type, :bytes)
"#
);

/// Store `cover` as the candidate's: its row, with the bytes a remote one was
/// fetched with, and the copies a catalog serves of a remote one. Every caller
/// writes it in the write that created or found the candidate's state row.
pub(super) fn save_cover(
    sql: &WriteContext<'_>,
    content_hash: &str,
    cover: &PreparedCover,
) -> Result<(), DbError> {
    let selection = cover.selection();
    let columns = cover_columns(&selection);
    let fetched = match cover {
        PreparedCover::Remote { fetched, .. } => {
            Some((fetched.content_type.as_str(), fetched.bytes.as_slice()))
        }
        PreparedCover::Local(_) | PreparedCover::Embedded(_) => None,
    };
    let pick_fetch = cover.pick_fetch();
    let entry = pick_fetch
        .map(|pick_fetch| serde_json::to_string(&pick_fetch.entry))
        .transpose()
        .map_err(|error| DbError::encode("the entry a cover's fetch took", error))?;
    // The copies reference the previous choice's address, which the upsert
    // replaces, so they go first.
    sql.run(&DeleteCoverCopiesParams { content_hash })?;
    sql.run(&UpsertCoverParams {
        content_hash,
        kind: columns.kind,
        file_id: columns.file_id,
        embedded_hash: columns.embedded_hash,
        url: columns.url,
        source: columns.source,
        content_type: fetched.map(|(content_type, _)| content_type),
        fetch_id: pick_fetch.map(|pick_fetch| pick_fetch.fetch_id.as_str()),
        entry,
        bytes: fetched.map(|(_, bytes)| bytes),
    })?;
    if let PreparedCover::Remote { image, .. } = cover {
        for copy in &image.downscaled {
            sql.run(&InsertCoverCopyParams {
                content_hash,
                image_url: &image.url,
                max_edge: copy.max_edge,
                url: &copy.url,
            })?;
        }
    }
    Ok(())
}

/// Remove the candidate's cover choice.
pub(super) fn delete_cover(sql: &WriteContext<'_>, content_hash: &str) -> Result<(), DbError> {
    sql.run(&DeleteCoverParams { content_hash })?;
    Ok(())
}

// The entry of a pick's covers that gave the candidate's cover.
coven::read!(
    CoverEntryOf(content_hash: String) { entry: Option<String> },
    r#"
    SELECT cover.entry
    FROM import_candidate_cover AS cover
    WHERE cover.content_hash = :content_hash
"#
);

fn entry_of(json: &str) -> Result<ArchiveCover, DbError> {
    serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json("the entry a cover's fetch took", json, error))
}

/// The entry of a pick's covers that gave the cover the candidate
/// `content_hash` has; `None` for one with no cover from a pick's fetch.
pub(super) fn load_cover_entry_on(
    sql: &impl bae_store::ReadStatements,
    content_hash: &str,
) -> Result<Option<ArchiveCover>, DbError> {
    let request = CoverEntryOfParams { content_hash: content_hash.to_string() };
    statement_optional(sql, &request)?
        .and_then(|row| row.entry)
        .map(|entry| entry_of(&entry))
        .transpose()
}

/// One candidate's chosen cover as SQLite holds it, with the copies the
/// catalog serves of a remote one as a JSON array.
#[derive(Clone, PartialEq)]
pub struct StoredCover {
    kind: String,
    file_id: Option<String>,
    embedded_hash: Option<String>,
    url: Option<String>,
    source: Option<String>,
    copies: String,
}

impl StoredCover {
    /// The columns of a cover a pane's read selects.
    pub fn new(
        kind: String,
        file_id: Option<String>,
        embedded_hash: Option<String>,
        url: Option<String>,
        source: Option<String>,
        copies: String,
    ) -> Self {
        Self { kind, file_id, embedded_hash, url, source, copies }
    }
}

impl StoredCover {
    pub fn selection(self) -> Result<CoverSelection, DbError> {
        // A kind whose column is NULL: the table's CHECK keeps each kind's
        // columns filled, so it is a row nothing here writes.
        let absent = |column: &str| {
            DbError::unreadable(
                format!("import_candidate_cover.{column} of a {} cover", self.kind),
                None::<String>,
            )
        };
        match self.kind.as_str() {
            "local" => Ok(CoverSelection::Local(self.file_id.ok_or_else(|| absent("file_id"))?)),
            "embedded" => Ok(CoverSelection::Embedded(
                self.embedded_hash.ok_or_else(|| absent("embedded_hash"))?,
            )),
            "remote" => Ok(CoverSelection::Remote(
                RemoteImageSet::stored(
                    self.url.ok_or_else(|| absent("url"))?,
                    copies_of(&self.copies)?,
                ),
                {
                    let source = self.source.ok_or_else(|| absent("source"))?;
                    Catalog::from_str(&source).map_err(|_unknown| {
                        DbError::unreadable("import_candidate_cover.source", &source)
                    })?
                },
            )),
            other => Err(DbError::unreadable("import_candidate_cover.kind", other)),
        }
    }
}

// The cover each candidate chose, with the copies the catalog serves of a
// remote one as a JSON array, and the bytes a remote one was fetched with.
coven::fragment!(
    ChosenCover {
        prepared_copies: String,
        prepared_content_type: Option<String>,
        prepared_fetch_id: Option<String>,
        prepared_entry: Option<String>,
        prepared_bytes: Option<Vec<u8>>,
        prepared_hash: sql
    },
    r#"
    SELECT cover.content_hash AS prepared_hash, cover.kind AS prepared_kind,
        cover.file_id AS prepared_file_id, cover.embedded_hash AS prepared_embedded_hash,
        cover.url AS prepared_url,
        cover.source AS prepared_source,
        (SELECT json_group_array(json_object('url', copy.url, 'max_edge', copy.max_edge)
                    ORDER BY copy.max_edge)
         FROM import_candidate_cover_copy AS copy
         WHERE copy.content_hash = cover.content_hash AND copy.image_url = cover.url)
            AS prepared_copies,
        cover.content_type AS prepared_content_type, cover.fetch_id AS prepared_fetch_id,
        cover.entry AS prepared_entry, cover.bytes AS prepared_bytes
    FROM import_candidate_cover AS cover
"#
);

impl ChosenCover {
    /// The cover the row chose, with the bytes stored for it: a remote one
    /// with the image its write fetched, which its row holds, a folder's
    /// image as it is.
    pub(super) fn prepared(self) -> Result<PreparedCover, DbError> {
        let ChosenCover {
            prepared_kind,
            prepared_file_id,
            prepared_embedded_hash,
            prepared_url,
            prepared_source,
            prepared_copies,
            prepared_content_type,
            prepared_fetch_id,
            prepared_entry,
            prepared_bytes,
            ..
        } = self;
        let selection = StoredCover::new(
            prepared_kind,
            prepared_file_id,
            prepared_embedded_hash,
            prepared_url,
            prepared_source,
            prepared_copies,
        )
        .selection()?;
        Ok(match selection {
            CoverSelection::Local(file_id) => PreparedCover::Local(file_id),
            CoverSelection::Embedded(hash) => PreparedCover::Embedded(hash),
            CoverSelection::Remote(image, source) => {
                // The table's CHECK keeps a remote row's bytes filled, so one
                // without them is a row nothing here writes.
                let (Some(content_type), Some(bytes)) = (prepared_content_type, prepared_bytes)
                else {
                    return Err(DbError::unreadable(
                        "the fetched bytes of a remote import_candidate_cover",
                        image.url,
                    ));
                };
                let fetched = bae_catalogs::remote_image::RemoteImage {
                    content_type: ContentType::from_mime(&content_type),
                    bytes,
                };
                // The table's CHECK keeps the two filled together.
                let pick_fetch = match (prepared_fetch_id, prepared_entry) {
                    (Some(fetch_id), Some(entry)) => {
                        Some(PickFetch { fetch_id, entry: entry_of(&entry)? })
                    }
                    (None, None) => None,
                    _ => {
                        return Err(DbError::unreadable(
                            "the pick fetch of a remote import_candidate_cover",
                            image.url,
                        ))
                    }
                };
                PreparedCover::Remote { image, source, fetched, pick_fetch }
            }
        })
    }
}

impl ImportTables {
    /// Plant damage for a test: a local cover for `content_hash` naming
    /// `file_id`, a file the scan did not store. No write stores such a row;
    /// a damaged store holds one, and the cover reads check for it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn damage_cover_file_for_test(
        &self,
        content_hash: &str,
        file_id: &str,
    ) -> Result<(), DbError> {
        let (content_hash, file_id) = (content_hash.to_string(), file_id.to_string());
        self.store
            .call(move |sql| {
                sql.run(&PlantCoverRowParams {
                    content_hash: &content_hash,
                    kind: "local",
                    file_id: Some(&file_id),
                    embedded_hash: None,
                    url: None,
                    source: None,
                    content_type: None,
                    bytes: None,
                })?;
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
#[path = "cover_rows_tests.rs"]
pub mod tests;

#[cfg(any(test, feature = "test-utils"))]
impl ImportTables {
    /// Refuse every write of a catalog's picture as a candidate's cover, in
    /// the library file in `directory`, as a full disk would.
    pub async fn refuse_remote_covers_for_test(directory: &std::path::Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_candidate_cover",
                "CREATE TRIGGER refuse_remote_covers BEFORE INSERT ON import_candidate_cover \
                 WHEN NEW.kind = 'remote' \
                 BEGIN SELECT RAISE(ABORT, 'planted: the disk is full'); END;",
            )
        })
        .await;
    }
}
