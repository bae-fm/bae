//! The copies of an import candidate's pictures, `import_picture_copy`: what
//! owns a picture (the candidate whose scan holds its file, and the volume the
//! file is on), the copies kept for it, and the writes that drop them when
//! their candidate leaves the import list. Its table is `picture_copies.sql`.

use super::folder_scans::columns::volume_of;
use super::*;
use crate::folder_scanner::FileVersion;
use crate::ImportPicture;
use crate::VolumeKind;
use bae_pictures::{CopyFormat, PictureCopy, PictureStep};
use std::path::Path;

/// A picture of the import list as its copies are kept: the candidate that
/// holds it and the volume that candidate's watched folder is on, which the
/// picture's reads wait behind, and what names the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PictureOwner {
    /// Coven's bytes for the watched folder, which names the volume.
    pub(crate) watched_folder_path: Vec<u8>,
    candidate_path: Vec<u8>,
    pub(crate) volume: VolumeKind,
    source: CopySource,
}

/// What names a picture whose copies are kept.
#[derive(Debug, Clone, PartialEq, Eq)]
enum CopySource {
    /// An image file, by coven's bytes for its path and the version the scan
    /// read.
    Folder { path: Vec<u8>, size: i64, modified_at_ns: i64 },
    /// A picture embedded in the candidate's audio, by its hash.
    Embedded { hash: String },
}

fn step_column(step: PictureStep) -> i64 {
    i64::from(step.edge())
}

/// A picture of the import list: its owner, and the copy at the step that
/// was asked for when its candidate keeps one.
pub(crate) struct OwnedPicture {
    pub(crate) owner: PictureOwner,
    pub(crate) kept: Option<PictureCopy>,
}

coven::write!(
    StorePictureCopy(
        watched_folder_path: &'p [u8],
        candidate_path: &'p [u8],
        source_path: &'p [u8],
        source_size: i64,
        source_modified_at_ns: i64,
        step: i64,
        format: &'static str,
        bytes: &'p [u8],
    ),
    r#"
    INSERT INTO import_picture_copy
        (watched_folder_path, candidate_path, source_path, source_size,
         source_modified_at_ns, step, format, bytes)
    SELECT :watched_folder_path, :candidate_path, :source_path, :source_size,
        :source_modified_at_ns, :step, :format, :bytes
    WHERE EXISTS (
        SELECT 1
        FROM @crate::tables::folder_scans::row_fragments::HeldCandidates AS candidate
        WHERE candidate.watched_folder_path = :watched_folder_path
            AND candidate.path = :candidate_path)
    ON CONFLICT DO NOTHING
"#
);

coven::write!(
    StoreEmbeddedPictureCopy(
        watched_folder_path: &'p [u8],
        candidate_path: &'p [u8],
        hash: &'p str,
        step: i64,
        format: &'static str,
        bytes: &'p [u8],
    ),
    r#"
    INSERT INTO import_embedded_picture_copy
        (watched_folder_path, candidate_path, hash, step, format, bytes)
    SELECT :watched_folder_path, :candidate_path, :hash, :step, :format, :bytes
    WHERE EXISTS (
        SELECT 1
        FROM @crate::tables::folder_scans::row_fragments::HeldCandidates AS candidate
        WHERE candidate.watched_folder_path = :watched_folder_path
            AND candidate.path = :candidate_path)
    ON CONFLICT DO NOTHING
"#
);

// The candidate whose scan holds the folder image at `source_path`, in that
// version, with the copy at `step` it keeps of it, if any: with no step the
// copy matches nothing.
coven::read!(
    writer FolderPictureOwner(
        source_path: Vec<u8>,
        source_size: i64,
        modified_at_ns: i64,
        step: Option<i64>
    ),
    r#"
    SELECT file.watched_folder_path, file.candidate_path, file.volume, kept.format, kept.bytes
    FROM @crate::tables::folder_scans::row_fragments::HeldArtworkFiles AS file
    LEFT JOIN import_picture_copy AS kept
      ON kept.watched_folder_path = file.watched_folder_path
     AND kept.candidate_path = file.candidate_path
     AND kept.source_path = :source_path
     AND kept.source_size = :source_size AND kept.source_modified_at_ns = :modified_at_ns
     AND kept.step = :step
    WHERE file.absolute_path = :source_path AND file.size = :source_size
      AND file.modified_at_ns = :modified_at_ns
    LIMIT 1
"#
);

// The candidate at `candidate`, whose snapshot holds the embedded picture
// `hash`, with the copy at `step` it keeps of it, if any: with no step the
// copy matches nothing.
coven::read!(
    writer EmbeddedPictureOwner(hash: String, step: Option<i64>, candidate: crate::CandidateKey),
    r#"
    SELECT candidate.watched_folder_path, candidate.path AS candidate_path, candidate.volume,
           kept.format, kept.bytes
    FROM @crate::tables::folder_scans::row_fragments::HeldCandidateVolumes AS candidate
    JOIN @crate::tables::folder_scans::row_fragments::CandidateEmbeddedPictures AS picture
      ON picture.candidate_key = candidate.path AND picture.hash = :hash
    LEFT JOIN import_embedded_picture_copy AS kept
      ON kept.watched_folder_path = candidate.watched_folder_path
     AND kept.candidate_path = candidate.path
     AND kept.hash = :hash AND kept.step = :step
    WHERE candidate.path = :candidate
    LIMIT 1
"#
);

impl ImportTables {
    /// The candidate whose scan holds the picture, or `None` when none does:
    /// a file that is not an image of a stored candidate, or a picture its
    /// tags do not embed, is no picture of the import list. An embedded
    /// picture belongs to the candidate its source names. With a `step`, the
    /// owner comes with the copy at that step its candidate keeps, if it keeps
    /// one.
    pub(crate) async fn picture_owner(
        &self,
        source: &ImportPicture,
        step: Option<PictureStep>,
    ) -> Result<Option<OwnedPicture>, DbError> {
        let step = step.map(step_column);
        let source = source.clone();
        self.store
            .read(move |sql| {
                let (found, copy_source) = match &source {
                    ImportPicture::Folder { file } => {
                        let FileVersion { path, size, modified_at_ns } = file;
                        let source_path = coven::path_bytes(path);
                        let source_size = to_i64(*size, "a picture file's size")?;
                        let found = bae_store::statement_optional(
                            &sql,
                            &FolderPictureOwnerParams {
                                source_path: source_path.clone(),
                                source_size,
                                modified_at_ns: *modified_at_ns,
                                step,
                            },
                        )?
                        .map(|found| {
                            (
                                found.watched_folder_path,
                                found.candidate_path,
                                found.volume,
                                found.format,
                                found.bytes,
                            )
                        });
                        let copy_source = CopySource::Folder {
                            path: source_path,
                            size: source_size,
                            modified_at_ns: *modified_at_ns,
                        };
                        (found, copy_source)
                    }
                    ImportPicture::Embedded { candidate, hash } => {
                        let found = bae_store::statement_optional(
                            &sql,
                            &EmbeddedPictureOwnerParams {
                                hash: hash.clone(),
                                step,
                                candidate: candidate.clone(),
                            },
                        )?
                        .map(|found| {
                            (
                                found.watched_folder_path,
                                found.candidate_path,
                                found.volume,
                                found.format,
                                found.bytes,
                            )
                        });
                        (found, CopySource::Embedded { hash: hash.clone() })
                    }
                };
                found
                    .map(|(watched_folder_path, candidate_path, volume, format, bytes)| {
                        let kept = match (format, bytes) {
                            (Some(format), Some(bytes)) => {
                                let format =
                                    CopyFormat::from_stored_name(&format).ok_or_else(|| {
                                        DbError::unreadable("a kept picture copy's format", &format)
                                    })?;
                                Some(PictureCopy { format, bytes })
                            }
                            _ => None,
                        };
                        Ok(OwnedPicture {
                            owner: PictureOwner {
                                watched_folder_path,
                                candidate_path,
                                volume: volume_of(&volume)?,
                                source: copy_source,
                            },
                            kept,
                        })
                    })
                    .transpose()
            })
            .await
    }

    /// Keep `copy` as the copy of the owner's picture at `step` for its
    /// candidate. A candidate that left the list since the owner was read
    /// keeps nothing, and the copy is not stored.
    pub(crate) async fn store_picture_copy(
        &self,
        owner: &PictureOwner,
        step: PictureStep,
        copy: &PictureCopy,
    ) -> Result<(), DbError> {
        let owner = owner.clone();
        let format = copy.format.stored_name();
        let bytes = copy.bytes.clone();
        self.store
            .write(move |sql| {
                match &owner.source {
                    CopySource::Folder { path, size, modified_at_ns } => {
                        sql.run(&StorePictureCopyParams {
                            watched_folder_path: &owner.watched_folder_path,
                            candidate_path: &owner.candidate_path,
                            source_path: path,
                            source_size: *size,
                            source_modified_at_ns: *modified_at_ns,
                            step: step_column(step),
                            format,
                            bytes: &bytes,
                        })?;
                    }
                    CopySource::Embedded { hash } => {
                        sql.run(&StoreEmbeddedPictureCopyParams {
                            watched_folder_path: &owner.watched_folder_path,
                            candidate_path: &owner.candidate_path,
                            hash,
                            step: step_column(step),
                            format,
                            bytes: &bytes,
                        })?;
                    }
                }
                Ok(())
            })
            .await
    }

    /// How many copies the owner's candidate keeps.
    #[cfg(test)]
    pub(crate) async fn picture_copy_count(&self, owner: &PictureOwner) -> Result<u64, DbError> {
        let owner = owner.clone();
        self.store
            .read(move |sql| {
                Ok(bae_store::statement_row(
                    &sql,
                    &CopiesOfCandidateParams {
                        watched_folder_path: owner.watched_folder_path,
                        candidate_path: owner.candidate_path,
                    },
                )?
                .copies)
            })
            .await
    }
}

// How many copies the candidate at `:candidate_path` under
// `:watched_folder_path` keeps.
#[cfg(test)]
coven::read!(
    writer CopiesOfCandidate(watched_folder_path: Vec<u8>, candidate_path: Vec<u8>) {
        copies: u64
    },
    r#"
    SELECT (SELECT COUNT(*)
            FROM import_picture_copy AS copy
            WHERE copy.watched_folder_path = :watched_folder_path
              AND copy.candidate_path = :candidate_path)
         + (SELECT COUNT(*)
            FROM import_embedded_picture_copy AS copy
            WHERE copy.watched_folder_path = :watched_folder_path
              AND copy.candidate_path = :candidate_path) AS copies
"#
);

coven::write!(
    ForgetCopiesForHash(content_hash: &'p str),
    r#"
    DELETE FROM import_picture_copy
    WHERE (watched_folder_path, candidate_path) IN (
        SELECT candidate.watched_folder_path, candidate.path
        FROM @crate::tables::folder_scans::row_fragments::HeldCandidates AS candidate
        WHERE candidate.content_hash = :content_hash)
"#
);

coven::write!(
    ForgetEmbeddedCopiesForHash(content_hash: &'p str),
    r#"
    DELETE FROM import_embedded_picture_copy
    WHERE (watched_folder_path, candidate_path) IN (
        SELECT candidate.watched_folder_path, candidate.path
        FROM @crate::tables::folder_scans::row_fragments::HeldCandidates AS candidate
        WHERE candidate.content_hash = :content_hash)
"#
);

/// Drop every copy of the candidates holding `content_hash`, inside the write
/// that imports them: an imported candidate leaves the import list.
pub(super) fn forget_for_hash_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    sql.run(&ForgetCopiesForHashParams { content_hash })?;
    sql.run(&ForgetEmbeddedCopiesForHashParams { content_hash })?;
    Ok(())
}

coven::write!(
    ForgetCopiesForFolder(candidate_path: Vec<u8>),
    r#"DELETE FROM import_picture_copy WHERE candidate_path = :candidate_path"#
);

coven::write!(
    ForgetEmbeddedCopiesForFolder(candidate_path: Vec<u8>),
    r#"DELETE FROM import_embedded_picture_copy WHERE candidate_path = :candidate_path"#
);

/// Drop every copy of the candidate in the folder `candidate_path`, inside the
/// write that sets it aside.
pub(super) fn forget_for_folder_on(
    sql: &WriteContext<'_>,
    candidate_path: &Path,
) -> Result<(), DbError> {
    let candidate_path = coven::path_bytes(candidate_path);
    sql.run(&ForgetCopiesForFolderParams { candidate_path: candidate_path.clone() })?;
    sql.run(&ForgetEmbeddedCopiesForFolderParams { candidate_path })?;
    Ok(())
}
