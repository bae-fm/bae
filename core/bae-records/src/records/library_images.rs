//! Reading a library image's bytes: a release's cover copies, an artist's
//! image and a kept picture of a person, each read through coven from
//! wherever coven has it, in one place of the budget of open files.
use super::*;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_types::library_image::LibraryImage;
use bae_types::picture_slot::PictureSlot;
use bae_util::running_shares::ShareWatch;

/// Why a library image's bytes could not be read: its row could not be read,
/// or coven could not read its file.
#[derive(Debug, thiserror::Error)]
pub enum ImageReadError {
    #[error(transparent)]
    Database(#[from] DbError),
    /// coven could not read the image's file: `operation` names the image.
    #[error("{operation}: {error}")]
    FileRead {
        operation: String,
        #[source]
        error: Box<coven::FileReadError>,
    },
    /// The header of the copy of a cover, which says its size, did not give
    /// it: `copy` names the copy.
    #[error("reading the size of the {copy}: {reason}")]
    CopySize { copy: String, reason: String },
}

impl ImageReadError {
    /// The class the person is shown: the store's own, or coven's for its
    /// read of the file, which says whether it was the network.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::FileRead { error, .. } => bae_diagnostics::file_read_category(error),
            Self::CopySize { .. } => bae_diagnostics::UiErrorCategory::Internal,
        }
    }
}

/// A bug the row's read or coven's read of the file carried back, which its
/// owner reported as it returned.
impl bae_util::task_failure::ReportedBug for ImageReadError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Database(error) => error.reported_bug(),
            Self::FileRead { error, .. } => error.reported_bug(),
            Self::CopySize { .. } => None,
        }
    }
}

impl TypedError for ImageReadError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, ImageReadError { Database, FileRead, CopySize }));
        match self {
            Self::Database(error) => error.record(fields),
            Self::FileRead { error, .. } => error.record(fields),
            Self::CopySize { .. } => {}
        }
    }
}

impl Records {
    /// Read a library image's bytes. The [`ImageRef`] carries the image kind,
    /// so the read goes directly to the table/namespace that produced the
    /// ref. A cover has two copies: `slot`, the slot that draws it, picks the
    /// browse copy or the large one, and a read with no slot takes the large
    /// copy. A slot that crops takes the large copy when the browse copy's
    /// shorter side does not cover it. An artist's image has one copy.
    pub async fn read_image_bytes(
        &self,
        image: &ImageRef,
        slot: Option<PictureSlot>,
        files: &coven::FileBudget,
    ) -> Result<Option<Vec<u8>>, ImageReadError> {
        match image.image_type {
            LibraryImageType::Cover => match slot {
                None => self.read_cover_copy(&image.id, CoverCopy::Large, files).await,
                Some(slot) => self.read_cover_for_slot(&image.id, slot, files).await,
            },
            LibraryImageType::Artist | LibraryImageType::PersonPicture => {
                let artist = self.read_library_image(&image.id, &image.image_type, files).await?;
                Ok(artist.map(|image| image.bytes))
            }
        }
    }

    /// The copy of the release's cover that `slot` draws; `None` when the
    /// release has no cover.
    async fn read_cover_for_slot(
        &self,
        release_id: &str,
        slot: PictureSlot,
        files: &coven::FileBudget,
    ) -> Result<Option<Vec<u8>>, ImageReadError> {
        let copy = CoverCopy::covering(slot.pixels);
        let Some(bytes) = self.read_cover_copy(release_id, copy, files).await? else {
            return Ok(None);
        };
        // bae keeps no copy longer than the large one.
        if copy == CoverCopy::Large {
            return Ok(Some(bytes));
        }
        let (width, height) = bae_util::stored_image::dimensions(&bytes).map_err(|reason| {
            ImageReadError::CopySize {
                copy: format!("{copy:?} copy of {release_id}'s cover"),
                reason,
            }
        })?;
        match slot.longer_copy_edge(u32::from(copy.step().edge()), width, height) {
            Some(_) => self.read_cover_copy(release_id, CoverCopy::Large, files).await,
            None => Ok(Some(bytes)),
        }
    }

    /// The large copy of the release's cover, the most bae keeps of it
    /// besides its original; `None` when the release has no cover. For a
    /// test that checks a stored cover's bytes.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn read_cover_image_bytes(
        &self,
        release_id: &str,
        files: &coven::FileBudget,
    ) -> Result<Option<Vec<u8>>, ImageReadError> {
        self.read_cover_copy(release_id, CoverCopy::Large, files).await
    }

    /// One copy of the release's cover; `None` when the release has no cover.
    pub async fn read_cover_copy(
        &self,
        release_id: &str,
        copy: CoverCopy,
        files: &coven::FileBudget,
    ) -> Result<Option<Vec<u8>>, ImageReadError> {
        let Some(picture) = self.cover_copy(release_id, copy).await? else {
            return Ok(None);
        };
        self.read_image_file(
            &format!("{copy:?} copy of {release_id}'s cover"),
            &picture.file,
            files,
        )
        .await
        .map(Some)
    }

    /// A library image by its subject id and kind, its format with its bytes,
    /// both from one read of its row; for a cover, its large copy. `None` when
    /// the library holds no such image.
    pub async fn read_library_image(
        &self,
        id: &str,
        image_type: &LibraryImageType,
        files: &coven::FileBudget,
    ) -> Result<Option<LibraryImage>, ImageReadError> {
        let what = match image_type {
            LibraryImageType::Cover => format!("large copy of {id}'s cover"),
            LibraryImageType::Artist => format!("image {id}"),
            LibraryImageType::PersonPicture => format!("picture {id}"),
        };
        let Some(picture) = self.library_picture(id, image_type, CoverCopy::Large).await? else {
            return Ok(None);
        };
        let bytes = self.read_image_file(&what, &picture.file, files).await?;
        Ok(Some(LibraryImage { content_type: picture.content_type, bytes }))
    }

    /// The picture of a library image by its subject id and kind, `copy`
    /// naming which of a cover's copies; `None` when the library holds no
    /// such image.
    async fn library_picture(
        &self,
        id: &str,
        image_type: &LibraryImageType,
        copy: CoverCopy,
    ) -> Result<Option<files::LibraryPicture>, DbError> {
        match image_type {
            LibraryImageType::Cover => self.cover_copy(id, copy).await,
            LibraryImageType::Artist => self.person_picture(id).await,
            LibraryImageType::PersonPicture => self.kept_person_picture(id).await,
        }
    }

    /// The share of the read of the file that
    /// [`read_image_bytes`](Self::read_image_bytes) reads for `image` in
    /// `slot`, as it moves; `None` when the library holds no such image.
    pub async fn watch_image_read(
        &self,
        image: &ImageRef,
        slot: PictureSlot,
    ) -> Result<Option<ShareWatch<coven::FileId>>, DbError> {
        let copy = CoverCopy::covering(slot.pixels);
        let picture = self.library_picture(&image.id, &image.image_type, copy).await?;
        Ok(picture.map(|picture| self.watch_file_read(picture.file.id())))
    }

    /// The bytes of the image file `file`, which `what` names, read in one
    /// place of `files`.
    pub async fn read_image_file(
        &self,
        what: &str,
        file: &coven::FileRef,
        files: &coven::FileBudget,
    ) -> Result<Vec<u8>, ImageReadError> {
        let lease = bae_store::lease_one(files).await;
        self.read_whole_file(file, &lease).await.map_err(|error| ImageReadError::FileRead {
            operation: format!("read {what}"),
            error: Box::new(error),
        })
    }
}
