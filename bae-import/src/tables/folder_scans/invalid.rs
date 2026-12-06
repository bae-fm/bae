//! A folder that failed validation, as its row under Skipped and the pane
//! looking into it read it: what its scan row stores. The scan judged the
//! folder's files when it wrote the row, so no read judges them again.

use super::columns::proposed_role_of;
use super::*;
use crate::folder_scanner::{FileVersion, InvalidReason, ProposedRole, SkippedTags};
use crate::mapping::file_name;
use crate::triage::InvalidRow;
use crate::CandidateKey;
use crate::{MappingFile, MappingImage, MappingRole};

/// An image as [`super::fragments::LeadingImage`] gives it: its path, its
/// size and its modification time.
#[derive(serde::Deserialize)]
pub(crate) struct StoredImage(
    #[serde(deserialize_with = "path_column::from_hex")] PathBuf,
    i64,
    i64,
);

/// The value of the JSON a statement gave as `what`, where it gave any.
fn stored_json<T: serde::de::DeserializeOwned>(
    what: &str,
    json: Option<String>,
) -> Result<Option<T>, DbError> {
    json.map(|json| {
        serde_json::from_str(&json).map_err(|error| DbError::unreadable_json(what, json, error))
    })
    .transpose()
}

/// The image a statement's [`super::fragments::LeadingImage`] gives.
fn leading_image(
    spread: Option<&super::fragments::LeadingImage>,
) -> Result<Option<StoredImage>, DbError> {
    let json = spread.map(|spread| spread.leading_image.clone());
    Ok(stored_json::<Option<StoredImage>>("a skipped folder's image", json)?.flatten())
}

/// Why a folder failed validation, as the `invalid_*` columns of its scan row
/// store it.
#[derive(Clone, PartialEq)]
pub(crate) struct StoredReason {
    pub(crate) kind: String,
    pub(crate) file_name: Option<String>,
    pub(crate) damaged_audio: Option<i64>,
    pub(crate) audio_bits: Option<i64>,
}

/// A folder that failed validation, as its scan row stores it.
#[derive(Clone, PartialEq)]
pub(crate) struct InvalidColumns {
    folder: PathBuf,
    separable: bool,
    reason: StoredReason,
    tags: Option<SkippedTags>,
    cover: Option<(PathBuf, i64, i64)>,
}

impl InvalidColumns {
    /// The columns of a folder that failed validation: its folder, whether a
    /// grouping reads it, why it failed, the album title and stored credits
    /// its tags give it, and the image it leads with.
    pub(crate) fn new(
        folder: PathBuf,
        separable: bool,
        reason: StoredReason,
        tags: Option<(String, Option<String>)>,
        cover: Option<StoredImage>,
    ) -> Result<Self, DbError> {
        let cover = cover.map(|StoredImage(path, size, modified)| (path, size, modified));
        let tags = tags
            .map(|(album_title, credits)| {
                let artist = crate::tables::stored_credits::line_of(credits.as_deref()).map_err(
                    |error| {
                        DbError::unreadable_json(
                            "a skipped folder's credits",
                            credits.clone().unwrap_or_default(),
                            error,
                        )
                    },
                )?;
                Ok::<_, DbError>(SkippedTags { album_title, artist })
            })
            .transpose()?;
        Ok(Self { folder, separable, reason, tags, cover })
    }

    /// The columns of a row of [`super::fragments::ScanItems`]; a row of
    /// another kind holds no reason, which reads as `None`.
    pub(crate) fn of(scan: &super::fragments::ScanItems) -> Result<Option<Self>, DbError> {
        let Some(reason) = scan.invalid_reason.clone() else {
            return Ok(None);
        };
        let cover = leading_image(scan.invalid_cover.as_ref())?;
        let tags = scan
            .invalid_album_title
            .clone()
            .map(|album_title| (album_title, scan.invalid_credits.clone()));
        Self::new(
            path_column::decode(scan.invalid_folder.clone())?,
            scan.invalid_separable,
            StoredReason {
                kind: reason,
                file_name: scan.invalid_file_name.clone(),
                damaged_audio: scan.invalid_damaged_audio,
                audio_bits: scan.invalid_audio_bits,
            },
            tags,
            cover,
        )
        .map(Some)
    }

    /// What the folder's tags call it, when they name an album.
    pub(crate) fn tags(self) -> Option<SkippedTags> {
        self.tags
    }

    /// The row of the folder stored at `key` under `watched_folder_path`,
    /// named `folder_name`.
    pub(crate) fn row(
        self,
        key: CandidateKey,
        folder_name: String,
        watched_folder_path: PathBuf,
    ) -> Result<InvalidRow, DbError> {
        let StoredReason { kind, file_name, damaged_audio, audio_bits } = self.reason;
        let reason = match (kind, file_name, damaged_audio, audio_bits) {
            (kind, Some(name), None, None) if kind == "same_name" => {
                InvalidReason::SameName { name }
            }
            (kind, None, Some(count), None) if kind == "damaged_audio" => {
                InvalidReason::DamagedAudio {
                    count: u32::try_from(count).map_err(|_too_large| {
                        DbError::unreadable("scan_candidate.invalid_damaged_audio", count)
                    })?,
                }
            }
            (kind, Some(name), None, Some(bits)) if kind == "deep_audio" => {
                InvalidReason::DeepAudio {
                    name,
                    bits: u32::try_from(bits).map_err(|_too_large| {
                        DbError::unreadable("scan_candidate.invalid_audio_bits", bits)
                    })?,
                }
            }
            (kind, None, None, None) if kind == "no_valid_audio" => InvalidReason::NoValidAudio,
            other => return Err(DbError::unreadable("scan_candidate.invalid_reason", other)),
        };
        let cover = match self.cover {
            Some((path, size, modified_at_ns)) => {
                Some(crate::CoverImageSource::Import(crate::ImportPicture::Folder {
                    file: FileVersion {
                        path,
                        size: to_u64(size, "a skipped image's size")?,
                        modified_at_ns,
                    },
                }))
            }
            None => None,
        };
        Ok(InvalidRow {
            candidate_key: key,
            folder: self.folder,
            folder_name,
            watched_folder_path,
            separable: self.separable,
            reason,
            tags: self.tags,
            cover,
        })
    }
}

// The scan row of the folder that failed validation stored at `key`; no row
// for no key, or a key of any other folder.
coven::read!(
    writer InvalidScan(key: Option<CandidateKey>),
    r#"
    SELECT listed.*
    FROM @crate::tables::folder_scans::listed_fragments::ListedScan AS listed
    WHERE listed.listed_key = :key AND listed.listed_invalid_reason IS NOT NULL
"#
);

/// The folder that failed validation stored at `key`, as its row shows it;
/// `None` when no folder that failed validation is stored there. Watched
/// roots never overlap and keys are absolute paths, so at most one root
/// holds it.
pub(crate) fn load_invalid_row(
    sql: &impl bae_store::WriterRead,
    key: &CandidateKey,
) -> Result<Option<InvalidRow>, DbError> {
    let request = InvalidScanParams { key: Some(key.clone()) };
    bae_store::statement_optional(sql, &request)?.map(invalid_row_of).transpose()
}

/// The head of the pane of the folder that failed validation, from the rows
/// of its read; `None` when the read names no such folder.
pub(crate) fn invalid_head_of(rows: Vec<InvalidScanRow>) -> Result<Option<InvalidRow>, DbError> {
    bae_store::at_most_one::<InvalidScanParams, _>(rows)?.map(invalid_row_of).transpose()
}

/// The folder that failed validation, from its scan row.
fn invalid_row_of(row: InvalidScanRow) -> Result<InvalidRow, DbError> {
    let scan = row.listed;
    let key = CandidateKey::from(scan.listed_key);
    // The statement keeps the rows that store a reason.
    let reason = scan.listed_invalid_reason.ok_or_else(|| {
        DbError::unreadable(format!("the reason folder {key} failed validation"), None::<String>)
    })?;
    let tags = stored_json("a skipped folder's tags", scan.listed_invalid_tags)?;
    let cover = leading_image(scan.listed_invalid_cover.as_ref())?;
    let columns = InvalidColumns::new(
        path_column::decode(scan.listed_folder)?,
        scan.listed_grouping_key.is_some(),
        StoredReason {
            kind: reason,
            file_name: scan.listed_invalid_file_name,
            damaged_audio: scan.listed_damaged_audio,
            audio_bits: scan.listed_audio_bits,
        },
        tags,
        cover,
    )?;
    columns.row(key, scan.listed_name, path_column::decode(scan.listed_root)?)
}

// The image files of the folder that failed validation stored at `key`, in
// the folder's order; no row for no key, or a key of any other folder.
coven::read!(
    writer SkippedImages(key: Option<CandidateKey>) {
        relative_path: String,
        absolute_path: Vec<u8>,
        size: i64,
        modified_at_ns: i64
    },
    r#"
    SELECT f.relative_path, f.absolute_path, f.size, f.modified_at_ns
    FROM scan_candidate AS c
    JOIN scan_skipped_file AS f
        ON f.watched_folder_path = c.watched_folder_path AND f.candidate_path = c.path
    WHERE c.path = :key AND c.kind = 'invalid' AND f.role = 'artwork'
    ORDER BY f.position
"#
);

// Every file of the folder that failed validation stored at `key` that is no
// image, in the folder's order, each with whether the preview player holds
// the whole of it, which is the stretch an audio file of this pane plays; no
// row for no key, or a key of any other folder.
coven::read!(
    writer SkippedOtherFiles(key: Option<CandidateKey>) {
        relative_path: String,
        absolute_path: Vec<u8>,
        size: i64,
        modified_at_ns: i64,
        role: String,
        audio_damage: Option<String>,
        audio_bits: Option<i64>,
        document_kind: Option<String>,
        previewing: bool
    },
    r#"
    SELECT f.relative_path, f.absolute_path, f.size, f.modified_at_ns, f.role, f.audio_damage,
           f.audio_bits, f.document_kind,
           previewed.previewed_state IS NOT NULL AS previewing
    FROM scan_candidate AS c
    JOIN scan_skipped_file AS f
        ON f.watched_folder_path = c.watched_folder_path AND f.candidate_path = c.path
    LEFT JOIN @bae_playback::tables::now::PreviewedWindow AS previewed
        ON previewed.previewed_path = f.absolute_path
       AND previewed.previewed_start_sample = 0
       AND previewed.previewed_end_sample IS NULL
    WHERE c.path = :key AND c.kind = 'invalid' AND f.role <> 'artwork'
    ORDER BY f.position
"#
);

/// The images of the folder that failed validation, from the rows of its
/// read, as the gallery shows them; `None` where the folder has none.
pub(crate) fn skipped_images_of(
    rows: Vec<SkippedImagesRow>,
) -> Result<Option<Vec<MappingImage>>, DbError> {
    let images = rows
        .into_iter()
        .map(|image| {
            Ok(MappingImage {
                name: file_name(&image.relative_path).to_string(),
                file_id: image.relative_path,
                file: FileVersion {
                    path: path_column::decode(image.absolute_path)?,
                    size: to_u64(image.size, "a skipped image's size")?,
                    modified_at_ns: image.modified_at_ns,
                },
            })
        })
        .collect::<Result<Vec<_>, DbError>>()?;
    Ok((!images.is_empty()).then_some(images))
}

/// Every other file of the folder that failed validation, from the rows of
/// its read, each with what it is (the damaged audio among them is why the
/// folder failed); `None` where the folder has none.
pub(crate) fn skipped_files_of(
    rows: Vec<SkippedOtherFilesRow>,
) -> Result<Option<Vec<MappingFile>>, DbError> {
    let files = rows
        .into_iter()
        .map(|file| {
            let path = path_column::decode(file.absolute_path)?;
            let role = mapping_role(proposed_role_of(
                &file.role,
                file.audio_damage.as_deref(),
                file.audio_bits,
                file.document_kind.as_deref(),
            )?);
            Ok(MappingFile {
                file_id: file.relative_path.clone(),
                name: file.relative_path,
                size: to_u64(file.size, "a skipped file's size")?,
                audition: (role == MappingRole::Audio).then(|| crate::FileAudition {
                    target: bae_track_audio::PreviewTarget::whole_file(path),
                    previewing: file.previewing,
                }),
                role,
            })
        })
        .collect::<Result<Vec<_>, DbError>>()?;
    Ok((!files.is_empty()).then_some(files))
}

/// What the pane lists a skipped file as. bae never imports a skipped folder,
/// so it never binds a cue sheet in one to audio, and the pane lists the
/// sheet as a document.
fn mapping_role(role: ProposedRole) -> MappingRole {
    match role {
        ProposedRole::Audio | ProposedRole::DeepAudio { .. } => MappingRole::Audio,
        ProposedRole::DamagedAudio { damage } => MappingRole::DamagedAudio { damage },
        ProposedRole::Cue | ProposedRole::Document { .. } => MappingRole::Document,
        ProposedRole::Image => MappingRole::Image,
        ProposedRole::DamagedImage => MappingRole::DamagedImage,
        ProposedRole::Other => MappingRole::Other,
    }
}
