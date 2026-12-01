//! The cover an import stores: the image its candidate's draft holds and
//! the copies bae makes of it.

use crate::cover_art::PreparedCover;
use crate::file_tag_snapshot::FileTagSnapshot;
use crate::folder_scanner::CandidateFile;
use crate::make_cover_copies;
use crate::ImportError;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::RemoteImage;
use bae_records::{CoverCopy, NewCover, NewCoverPicture, NewEmbeddedPicture};

/// Where the bytes of an import's cover come from. Nothing is chosen at
/// import: this is the candidate's stored selection, the image a person
/// chose, the one its identification fetched, or the folder's own cover the
/// scan stored for it.
pub(super) enum ImportCover {
    /// A catalog's image, its exact bytes as the draft's cover holds them,
    /// with the catalog and the address it came from. The import never
    /// fetches it.
    Remote { bytes: Vec<u8>, catalog: Catalog, url: String },
    /// An image file in the folder, by its path under the candidate's folder,
    /// read when the release is written.
    Local(String),
    /// A picture embedded in the candidate's audio, by its hash, which the
    /// file-tag snapshot that seeded the pane holds, so the import never
    /// opens the tags a second time.
    Embedded { hash: String },
}

impl ImportCover {
    /// The cover the draft holds, from the remote bytes it carries or the
    /// file-tag snapshot the import was queued with. A stored embedded
    /// cover names its picture exactly; no other snapshot image stands in for
    /// it.
    pub(super) fn selected(
        cover: Option<PreparedCover>,
        snapshot: &FileTagSnapshot,
    ) -> Result<Option<Self>, ImportError> {
        match cover {
            Some(PreparedCover::Remote { image, source, fetched }) => Ok(Some(Self::Remote {
                bytes: downloaded_cover(fetched)?,
                catalog: source,
                url: image.url,
            })),
            Some(PreparedCover::Local(path)) => Ok(Some(Self::Local(path))),
            Some(PreparedCover::Embedded(hash)) => {
                if !snapshot.holds_picture(&hash) {
                    return Err(ImportError::Internal {
                        detail: format!(
                            "Selected embedded picture {hash} is absent from the file-tag snapshot"
                        ),
                    });
                }
                Ok(Some(Self::Embedded { hash }))
            }
            None => Ok(None),
        }
    }

    /// The cover as the import writes it: the picture it is made from and its
    /// browse and large copies. A folder's image is the release's own file
    /// `release_file_ids` names, and its copies come from the copies its
    /// candidate keeps, read from the folder only when none exists. An
    /// embedded picture is the one of `embedded_pictures`, which the import
    /// writes with the release, whichever audio holds it; its copies come from
    /// the picture's bytes. A catalog's image becomes the cover's original,
    /// which the import keeps in the cover's own namespace beside the copies.
    pub(super) async fn made(
        self,
        pictures: &crate::pictures::ImportPictures,
        discovered_files: &[CandidateFile],
        embedded_pictures: &[NewEmbeddedPicture],
        release_file_ids: &std::collections::HashMap<std::path::PathBuf, String>,
        release_id: &str,
        diagnostics: &bae_diagnostics::Diagnostics,
    ) -> Result<NewCover, ImportError> {
        let (picture, copies) = match self {
            Self::Local(path) => {
                let file = folder_cover(discovered_files, &path)?;
                let file_id = release_file_id(release_file_ids, file, &path)?;
                let picture = crate::ImportPicture::Folder { file: file.version.clone() };
                let turn = bae_pictures::AskedTurn::unchanging(bae_pictures::PictureTurn::Visible);
                let written = if file.version.size <= CoverCopy::Large.limit() {
                    jpeg_as_written(pictures.open_original(picture.clone()).await?, diagnostics)
                        .await?
                } else {
                    None
                };
                let copy_of = |copy: CoverCopy| {
                    folder_copy(pictures, &picture, written.as_ref(), copy, turn.clone())
                };
                let (browse, large) =
                    (copy_of(CoverCopy::Browse).await?, copy_of(CoverCopy::Large).await?);
                (NewCoverPicture::ReleaseFile { file_id }, crate::cover_copies_of(browse, large)?)
            }
            Self::Embedded { hash } => {
                let picture = embedded_pictures
                    .iter()
                    .find(|picture| picture.hash == hash)
                    .ok_or_else(|| ImportError::Internal {
                        detail: format!(
                            "the selected embedded picture {hash} is not among the release's"
                        ),
                    })?;
                let copies = copies_of_bytes(picture.original.clone(), diagnostics).await?;
                (NewCoverPicture::Embedded { picture_id: picture.id.clone() }, copies)
            }
            Self::Remote { bytes, catalog, url } => {
                let copies = copies_of_bytes(bytes.clone(), diagnostics).await?;
                (NewCoverPicture::Original { bytes, catalog, url }, copies)
            }
        };
        Ok(NewCover { release_id: release_id.to_string(), picture, copies })
    }
}

/// The folder's picture as a JPEG stored as written, when it is one: a file of
/// another format is not read past its first two bytes.
async fn jpeg_as_written(
    mut origin: Box<dyn bae_pictures::PictureOrigin>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Option<bae_util::stored_image::JpegAsWritten>, ImportError> {
    let bytes = diagnostics
        .blocking("read a cover's original", move || {
            use std::io::Read;
            let mut bytes = Vec::new();
            (&mut origin).take(2).read_to_end(&mut bytes)?;
            if bytes != [0xFF, 0xD8] {
                return Ok(None);
            }
            origin.read_to_end(&mut bytes)?;
            Ok(Some(bytes))
        })
        .await?
        .map_err(|error: std::io::Error| ImportError::CoverArt {
            detail: format!("Failed to read the cover picture: {error}"),
        })?;
    match bytes {
        Some(bytes) => crate::cover_copies::jpeg_as_written(&bytes),
        None => Ok(None),
    }
}

/// The cover's `copy` of the folder's `picture`: the picture as written when
/// `written` is its own copy, else the copy its candidate keeps, read from the
/// folder only when none exists.
async fn folder_copy(
    pictures: &crate::pictures::ImportPictures,
    picture: &crate::ImportPicture,
    written: Option<&bae_util::stored_image::JpegAsWritten>,
    copy: CoverCopy,
    turn: bae_pictures::AskedTurn,
) -> Result<bae_pictures::PictureCopy, ImportError> {
    let as_written =
        written.map(|jpeg| crate::cover_copies::copy_as_written(jpeg, copy)).transpose()?.flatten();
    match as_written {
        Some(made) => Ok(made),
        None => pictures.read_copy(picture.clone(), copy.step(), turn).await,
    }
}

/// The cover's copies made from a picture held in memory, refused with the
/// format it names before libvips fails on it.
async fn copies_of_bytes(
    bytes: Vec<u8>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<bae_records::CoverCopies, ImportError> {
    bae_util::stored_image::inspect_image(&bytes)
        .map_err(|detail| ImportError::CoverArt { detail })?;
    make_cover_copies(bytes, diagnostics).await
}

/// The id the release gives `file`, the cover's picture at `path` under the
/// candidate's folder.
fn release_file_id(
    release_file_ids: &std::collections::HashMap<std::path::PathBuf, String>,
    file: &crate::folder_scanner::ScannedFile,
    path: &str,
) -> Result<String, ImportError> {
    release_file_ids.get(&file.version.path).cloned().ok_or_else(|| ImportError::Internal {
        detail: format!("the selected cover {path} has no release file"),
    })
}

/// One downloaded cover's bytes. Its content type is checked and dropped: the
/// resize re-encodes the bytes, so it does not describe what is stored.
fn downloaded_cover(image: RemoteImage) -> Result<Vec<u8>, ImportError> {
    let RemoteImage { bytes, content_type } = image;
    if matches!(content_type, bae_util::content_type::ContentType::OctetStream) {
        return Err(ImportError::CoverArt {
            detail: "Cover bytes aren't a recognized image format (PNG/JPEG/GIF/WebP/BMP)"
                .to_string(),
        });
    }
    Ok(bytes)
}

/// The selected cover's file among the folder's discovered files.
///
/// The path is the candidate's stored selection, so a folder that no longer
/// holds that image is a candidate whose selection no longer describes it,
/// and that is stated rather than replaced by some other image. Only the
/// artwork the folder offers as a cover can be it: a damaged image of the
/// same name is no cover.
fn folder_cover<'a>(
    discovered_files: &'a [CandidateFile],
    selected_cover_path: &str,
) -> Result<&'a crate::folder_scanner::ScannedFile, ImportError> {
    discovered_files
        .iter()
        .find(|entry| {
            entry.file.relative_path == selected_cover_path && entry.cover_choice().is_some()
        })
        .map(|entry| &entry.file)
        .ok_or_else(|| ImportError::LocalCover {
            detail: format!(
                "Selected cover {selected_cover_path} not found among discovered images"
            ),
        })
}

#[cfg(test)]
#[path = "cover_image_tests.rs"]
mod tests;
