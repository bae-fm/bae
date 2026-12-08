//! Reading a library image's bytes: a release's cover copies, an artist's
//! image and a kept picture of a person, each read through coven from
//! wherever coven has it, in one place of the budget of open files.
use super::*;

/// A library image as a client outside the app takes it.
pub struct LibraryImage {
    /// The format the bytes are in.
    pub content_type: ContentType,
    pub bytes: Vec<u8>,
}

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
}

impl ImageReadError {
    /// The class the person is shown: the store's own, or coven's for its
    /// read of the file, which says whether it was the network.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::FileRead { error, .. } => bae_diagnostics::file_read_category(error),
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
        }
    }
}

impl Records {
    /// Read a library image's bytes. The [`ImageRef`] carries the image kind,
    /// so the read goes directly to the table/namespace that produced the
    /// ref. A cover has two copies: `pixels`, the longer edge of the slot
    /// that draws it, picks the browse copy or the large one, and a read with
    /// no size takes the large copy. An artist's image has one copy.
    pub async fn read_image_bytes(
        &self,
        image: &ImageRef,
        pixels: Option<u32>,
        files: &coven::FileBudget,
    ) -> Result<Option<Vec<u8>>, ImageReadError> {
        match image.image_type {
            LibraryImageType::Cover => {
                let copy = pixels.map_or(CoverCopy::Large, CoverCopy::covering);
                self.read_cover_copy(&image.id, copy, files).await
            }
            LibraryImageType::Artist | LibraryImageType::PersonPicture => {
                let artist = self.read_library_image(&image.id, &image.image_type, files).await?;
                Ok(artist.map(|image| image.bytes))
            }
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
        let (picture, what) = match image_type {
            LibraryImageType::Cover => (
                self.cover_copy(id, CoverCopy::Large).await?,
                format!("large copy of {id}'s cover"),
            ),
            LibraryImageType::Artist => (self.person_picture(id).await?, format!("image {id}")),
            LibraryImageType::PersonPicture => {
                (self.kept_person_picture(id).await?, format!("picture {id}"))
            }
        };
        let Some(picture) = picture else {
            return Ok(None);
        };
        let bytes = self.read_image_file(&what, &picture.file, files).await?;
        Ok(Some(LibraryImage { content_type: picture.content_type, bytes }))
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
        self.store.read_file(file, &lease).await.map_err(|error| ImageReadError::FileRead {
            operation: format!("read {what}"),
            error: Box::new(error),
        })
    }
}
