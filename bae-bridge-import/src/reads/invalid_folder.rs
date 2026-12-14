//! A folder that failed validation, as the pane looking into it shows it: its
//! head, its images, and every other file with what it is.

use crate::types::{BridgeCandidateImages, BridgeInvalidCandidate, BridgeInvalidCandidateFiles};
use bae_bridge_shared::{BridgeMappingFile, BridgeMappingImage};
use bae_import::folder_scanner::FileVersion;
use bae_import::tables::folder_scans::invalid::InvalidFolderColumns;
use bae_import::{CandidateKey, FileAudition, MappingFile, MappingImage, MappingRole};
use bae_store::{DbError, Store};
use bae_track_audio::PreviewTarget;

// The folder that failed validation at `key`, with the columns its pane's head
// shows; no row for no key, or a key of any other folder.
coven::fragment!(
    InvalidHeadFolder(key: Option<bae_import::CandidateKey>) {
        separable: bool,
        listed_invalid_tags: Option<String>,
        listed_invalid_cover: Option<String>
    },
    r#"
    SELECT folder.listed_key, folder.listed_name, folder.listed_root, folder.listed_folder,
        folder.listed_grouping_key IS NOT NULL AS separable, folder.listed_invalid_reason,
        folder.listed_invalid_file_name, folder.listed_damaged_audio, folder.listed_audio_bits,
        folder.listed_invalid_tags, folder.listed_invalid_cover
    FROM @bae_import::tables::folder_scans::invalid::InvalidFolderAt(key: :key) AS folder
"#
);

coven::read!(
    InvalidHead(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT head.*
    FROM @crate::reads::invalid_folder::InvalidHeadFolder(key: :key) AS head
"#
);

// Each image of a folder that failed validation.
coven::fragment!(
    InvalidImage {
        candidate_key: sql,
        position: sql,
        role: sql,
        relative_path: String,
        absolute_path: Vec<u8>,
        size: u64,
        modified_at_ns: i64
    },
    r#"
    SELECT file.candidate_key, file.position, file.role, file.relative_path, file.absolute_path,
           file.size, file.modified_at_ns
    FROM @bae_import::tables::folder_scans::row_fragments::InvalidFolderFiles AS file
"#
);

// The images of the folder that failed validation at `key`, in the folder's
// order; no row for no key, or a key of any other folder.
coven::read!(
    InvalidImages(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT image.*
    FROM @crate::reads::invalid_folder::InvalidImage AS image
    WHERE image.candidate_key = :key AND image.role = 'artwork'
    ORDER BY image.position
"#
);

// Each file of a folder that failed validation, with the columns that say what
// it is.
coven::fragment!(
    InvalidFile {
        candidate_key: sql,
        position: sql,
        relative_path: String,
        absolute_path: Vec<u8>,
        size: u64,
        role: String,
        audio_damage: Option<String>,
        audio_bits: Option<i64>,
        document_kind: Option<String>
    },
    r#"
    SELECT file.candidate_key, file.position, file.relative_path, file.absolute_path, file.size,
           file.role, file.audio_damage, file.audio_bits, file.document_kind
    FROM @bae_import::tables::folder_scans::row_fragments::InvalidFolderFiles AS file
"#
);

// Every file of the folder that failed validation at `key` that is no image,
// in the folder's order, each with whether the preview player holds the whole
// of it, which is the stretch an audio file of this pane plays; no row for no
// key, or a key of any other folder.
coven::read!(
    InvalidOtherFiles(key: Option<bae_import::CandidateKey>) { previewing: bool },
    r#"
    SELECT file.*, previewed.previewed_state IS NOT NULL AS previewing
    FROM @crate::reads::invalid_folder::InvalidFile AS file
    LEFT JOIN @bae_playback::tables::now::PreviewedWindow AS previewed
        ON previewed.previewed_path = file.absolute_path
       AND previewed.previewed_start_sample = 0
       AND previewed.previewed_end_sample IS NULL
    WHERE file.candidate_key = :key AND file.role <> 'artwork'
    ORDER BY file.position
"#
);

/// The folder as the head of its pane shows it; `None` when the read names no
/// folder that failed validation.
fn head_of(rows: Vec<InvalidHeadRow>) -> Result<Option<BridgeInvalidCandidate>, DbError> {
    bae_store::at_most_one::<InvalidHeadParams, _>(rows)?
        .map(|row| {
            let head = row.head;
            let columns = InvalidFolderColumns {
                key: head.listed_key,
                name: head.listed_name,
                watched_folder: head.listed_root,
                folder: head.listed_folder,
                separable: head.separable,
                reason: Some(head.listed_invalid_reason),
                file_name: head.listed_invalid_file_name,
                damaged_audio: head.listed_damaged_audio,
                audio_bits: head.listed_audio_bits,
                tags: head.listed_invalid_tags,
                cover: head.listed_invalid_cover,
            };
            Ok(BridgeInvalidCandidate::from_core(columns.row()?))
        })
        .transpose()
}

/// The folder's images as the gallery shows them; `None` where it has none.
fn images_of(rows: Vec<InvalidImagesRow>) -> Result<Option<BridgeCandidateImages>, DbError> {
    let images = rows
        .into_iter()
        .map(|row| {
            let image = row.image;
            Ok(BridgeMappingImage::from_core(MappingImage {
                name: bae_import::file_name(&image.relative_path).to_string(),
                file_id: image.relative_path,
                file: FileVersion {
                    path: bae_store::path_column::decode(image.absolute_path)?,
                    size: image.size,
                    modified_at_ns: image.modified_at_ns,
                },
            }))
        })
        .collect::<Result<Vec<_>, DbError>>()?;
    Ok((!images.is_empty()).then_some(BridgeCandidateImages { images }))
}

/// The folder's files besides its images, each with what it is (the damaged
/// audio among them is why the folder failed); `None` where it has none.
fn files_of(
    rows: Vec<InvalidOtherFilesRow>,
) -> Result<Option<BridgeInvalidCandidateFiles>, DbError> {
    let files = rows
        .into_iter()
        .map(|row| {
            let InvalidOtherFilesRow { file, previewing } = row;
            let role = bae_import::tables::folder_scans::skipped_file_role(
                &file.role,
                file.audio_damage.as_deref(),
                file.audio_bits,
                file.document_kind.as_deref(),
            )?;
            let path = bae_store::path_column::decode(file.absolute_path)?;
            Ok(BridgeMappingFile::from_core(MappingFile {
                file_id: file.relative_path.clone(),
                name: file.relative_path,
                size: file.size,
                audition: (role == MappingRole::Audio)
                    .then(|| FileAudition { target: PreviewTarget::whole_file(path), previewing }),
                role,
            }))
        })
        .collect::<Result<Vec<_>, DbError>>()?;
    Ok((!files.is_empty()).then_some(BridgeInvalidCandidateFiles { files }))
}

/// The head of the folder that failed validation at the key the read is set
/// to, live. A new key points the same query at another folder.
pub(crate) fn subscribe_invalid_head(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<CandidateKey>, Option<BridgeInvalidCandidate>, DbError> {
    store
        .subscribe_reconfigurable(None, |key: &Option<CandidateKey>| {
            Ok(InvalidHeadParams { key: key.clone() })
        })
        .process(|_, rows| head_of(rows))
}

/// The images of the folder that failed validation at the key the read is set
/// to, live. A new key points the same query at another folder.
pub(crate) fn subscribe_invalid_images(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<CandidateKey>, Option<BridgeCandidateImages>, DbError> {
    store
        .subscribe_reconfigurable(None, |key: &Option<CandidateKey>| {
            Ok(InvalidImagesParams { key: key.clone() })
        })
        .process(|_, rows| images_of(rows))
}

/// The files besides its images of the folder that failed validation at the
/// key the read is set to, live, each with the preview player's mark. A new
/// key points the same query at another folder.
pub(crate) fn subscribe_invalid_files(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<
    Option<CandidateKey>,
    Option<BridgeInvalidCandidateFiles>,
    DbError,
> {
    store
        .subscribe_reconfigurable(None, |key: &Option<CandidateKey>| {
            Ok(InvalidOtherFilesParams { key: key.clone() })
        })
        .process(|_, rows| files_of(rows))
}

#[cfg(test)]
#[path = "invalid_folder_tests.rs"]
mod tests;
