//! A candidate's cover against what its scan stored: the cover a save may
//! store, and the choice a stored selection names, with the version its scan
//! read the artwork from. The pane and the list's row both read a candidate's
//! cover through it, so the two draw the same image under the same identity.

use super::*;
use crate::cover_art::{CoverChoice, CoverRefusal, PreparedCover};
use crate::CoverSelection;

coven::read!(
    writer CoverFile(content_hash: String, file_id: String) { supported: bool },
    r#"
    SELECT file.role, bae_supported_cover(file.relative_path) AS supported
    FROM scan_candidate AS candidate
    JOIN scan_candidate_file AS file
      ON file.watched_folder_path = candidate.watched_folder_path
     AND file.candidate_path = candidate.path
    WHERE candidate.content_hash = :content_hash AND file.relative_path = :file_id
    LIMIT 1
"#
);

/// Why `cover` cannot be the cover of the candidate whose files hash to
/// `content_hash`, or `None` when it can: a folder image must be a file the
/// scan stored as one of the folder's images, in a format a cover can be
/// (`bae_supported_cover`), and an embedded picture must be one the
/// file-tag snapshot holds: `in_saved_snapshot` says whether the snapshot the
/// save stores with the cover holds it, `None` when the save stores none. Every scan of these files holds the same paths, so any of them
/// answers. A catalog's image names nothing the scan holds.
pub(crate) fn cover_refusal(
    sql: &impl bae_store::WriterRead,
    content_hash: &str,
    cover: &PreparedCover,
    in_saved_snapshot: Option<bool>,
) -> Result<Option<CoverRefusal>, DbError> {
    match cover {
        PreparedCover::Remote { .. } => Ok(None),
        PreparedCover::Local(file_id) => {
            let file = bae_store::statement_optional(
                sql,
                &CoverFileParams {
                    content_hash: content_hash.to_owned(),
                    file_id: file_id.clone(),
                },
            )?;
            let file_id = file_id.clone();
            Ok(match file {
                None => Some(CoverRefusal::NotInFolder { file_id }),
                Some(file) if file.role != "artwork" => Some(CoverRefusal::NotAnImage { file_id }),
                Some(file) if !file.supported => Some(CoverRefusal::NotACover { file_id }),
                Some(_) => None,
            })
        }
        PreparedCover::Embedded(hash) => {
            let held = match in_saved_snapshot {
                Some(held) => held,
                None => super::tag_snapshot::embedded_picture_held(sql, content_hash, hash)?,
            };
            Ok((!held).then(|| CoverRefusal::NoTagArtwork { hash: hash.clone() }))
        }
    }
}

/// What the files a cover selection names are read from, as SQLite holds
/// it: a local selection reads one of the folder's images as the scan read it
/// (`NULL` for the others), and an embedded one reads a picture the candidate's
/// file-tag snapshot holds.
#[derive(Clone, PartialEq)]
pub(crate) struct CoverVersionColumns {
    local: (Option<Vec<u8>>, Option<i64>, Option<i64>),
    embedded_held: bool,
}

impl CoverVersionColumns {
    /// The versions as read: the chosen folder image's path, size and
    /// modification time, and whether the snapshot holds the chosen embedded
    /// picture.
    pub(crate) fn new(
        local: (Option<Vec<u8>>, Option<i64>, Option<i64>),
        embedded_held: bool,
    ) -> Self {
        Self { local, embedded_held }
    }

    /// The choice `selection` names for the candidate at `candidate_path`: a
    /// catalog's image as the selection holds it, one of the folder's images
    /// at the version the scan read, or a picture the file-tag snapshot
    /// stored.
    ///
    /// bae stores the selection under the candidate's content hash, which
    /// fixes its files, so a selection naming a file or picture the scan did
    /// not store is a damaged row, and the read fails naming it.
    pub(crate) fn choice(
        self,
        candidate_path: &CandidateKey,
        selection: &CoverSelection,
    ) -> Result<CoverChoice, DbError> {
        match selection {
            CoverSelection::Remote(image, source) => {
                Ok(CoverChoice::Remote { image: image.clone(), source: *source })
            }
            CoverSelection::Local(file_id) => {
                let (Some(path), Some(size), Some(modified_at_ns)) = self.local else {
                    return Err(DbError::unreadable(
                        format!(
                            "the file that candidate {candidate_path}'s stored cover choice names"
                        ),
                        file_id,
                    ));
                };
                Ok(CoverChoice::Local {
                    file_id: file_id.clone(),
                    file: crate::folder_scanner::FileVersion {
                        path: path_column::decode(path)?,
                        size: to_u64(size, "a scanned file's size")?,
                        modified_at_ns,
                    },
                })
            }
            CoverSelection::Embedded(hash) => {
                if !self.embedded_held {
                    return Err(DbError::unreadable(
                        format!(
                            "the picture that candidate {candidate_path}'s stored cover choice                              names"
                        ),
                        hash,
                    ));
                }
                Ok(CoverChoice::Embedded { candidate: candidate_path.clone(), hash: hash.clone() })
            }
        }
    }
}

/// The cover choice that a pane's read selects, as
/// [`crate::tables::import_state::fragments::CoverChoice`] names it.
pub(crate) fn cover_choice_of(
    cover: crate::tables::import_state::fragments::CoverChoice,
    key: &CandidateKey,
) -> Result<CoverChoice, DbError> {
    let versions = CoverVersionColumns {
        local: (cover.cover_local_path, cover.cover_local_size, cover.cover_local_modified),
        embedded_held: cover.cover_embedded_held,
    };
    let selection = crate::tables::import_state::StoredCover::new(
        cover.cover_kind,
        cover.cover_file_id,
        cover.cover_embedded_hash,
        cover.cover_url,
        cover.cover_source,
        cover.cover_copies,
    )
    .selection()?;
    versions.choice(key, &selection)
}
