//! The embedded pictures an import writes with its release: every distinct
//! picture the tags of the candidate's audio embed, each with the audio files
//! of the release whose tags hold it.

use std::collections::HashMap;
use std::path::PathBuf;

use bae_pictures::{AskedTurn, PictureTurn};
use bae_records::{NewEmbeddedPicture, NewEmbeddedPreview};

use super::ImportService;
use crate::file_tag_snapshot::FileTagSnapshot;
use crate::folder_scanner::CandidateFile;
use crate::{CandidateKey, ImportError, ImportPicture};

impl ImportService {
    /// The pictures `snapshot` holds, in the order each first appears, as the
    /// release `release_id` is written with them. `release_file_ids` names
    /// the row of each of `release_files` by the file's path; audio the
    /// release has no file of holds a picture without naming a file.
    pub(super) async fn embedded_pictures(
        &self,
        snapshot: &FileTagSnapshot,
        candidate_key: &CandidateKey,
        release_files: &[CandidateFile],
        release_file_ids: &HashMap<PathBuf, String>,
        release_id: &str,
    ) -> Result<Vec<NewEmbeddedPicture>, ImportError> {
        let mut made = Vec::with_capacity(snapshot.pictures.len());
        for (position, picture) in snapshot.pictures.iter().enumerate() {
            let position = u32::try_from(position).map_err(|_error| ImportError::Internal {
                detail: format!("{candidate_key} holds more embedded pictures than a position"),
            })?;
            let mut picture_type = None;
            let mut holders = Vec::new();
            for fact in &snapshot.files {
                let Some(held) = fact.pictures.iter().find(|held| held.hash == picture.hash) else {
                    continue;
                };
                picture_type.get_or_insert(held.picture_type);
                let file = release_files
                    .iter()
                    .find(|entry| entry.file.relative_path == fact.observation.relative_path);
                // Audio the release has no file of is left out: it holds the
                // picture and names no row. A release file with no id is a bug.
                if let Some(entry) = file {
                    let id = release_file_ids.get(&entry.file.version.path).ok_or_else(|| {
                        ImportError::Internal {
                            detail: format!(
                                "the release file {} has no id",
                                entry.file.relative_path
                            ),
                        }
                    })?;
                    holders.push(id.clone());
                }
            }
            let picture_type = picture_type.ok_or_else(|| ImportError::Internal {
                detail: format!(
                    "{candidate_key}'s embedded picture {} is held by none of its audio files",
                    picture.hash
                ),
            })?;
            let preview = self.embedded_preview(candidate_key, picture).await?;
            made.push(NewEmbeddedPicture {
                id: self.ids.new_id().to_string(),
                release_id: release_id.to_string(),
                hash: picture.hash.clone(),
                position,
                picture_type,
                original: picture.data.clone(),
                original_content_type: picture.content_type.clone(),
                preview,
                release_file_ids: holders,
            });
        }
        Ok(made)
    }

    /// The picture's preview: the picture itself when it fits the preview's
    /// size and its bytes fit a bound file, else a copy made at that size.
    async fn embedded_preview(
        &self,
        candidate_key: &CandidateKey,
        picture: &crate::file_tag_snapshot::EmbeddedPictureFact,
    ) -> Result<NewEmbeddedPreview, ImportError> {
        let edge = u32::from(NewEmbeddedPreview::STEP.edge());
        let (width, height) = bae_util::stored_image::dimensions(&picture.data)
            .map_err(|detail| ImportError::CoverArt { detail })?;
        let fits_a_bound_file =
            u64::try_from(picture.data.len()).is_ok_and(|length| length <= coven::BOUND_FILE_LIMIT);
        if width.max(height) <= edge && fits_a_bound_file {
            return Ok(NewEmbeddedPreview::Original);
        }
        let source = ImportPicture::Embedded {
            candidate: candidate_key.clone(),
            hash: picture.hash.clone(),
        };
        let turn = AskedTurn::unchanging(PictureTurn::Visible);
        let copy = self.pictures.read_copy(source, NewEmbeddedPreview::STEP, turn).await?;
        Ok(NewEmbeddedPreview::Made {
            content_type: crate::content_type_of(copy.format),
            bytes: copy.bytes,
        })
    }
}
