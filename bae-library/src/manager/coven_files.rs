//! Coven file surface for [`LibraryManager`]: file reference construction, byte reads
//! for release files and library images, library-image stores, cover-ref
//! lookups, pins, and the per-namespace cache budgets. Moves bytes /
//! file references / pins through the [`CovenHandle`] and [`Database`], distinct
//! from the sync-provider control in `sync.rs`.

use super::*;

impl LibraryManager {
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn release_file_ref_for_test(
        &self,
        file_id: &str,
    ) -> Result<coven::FileRef, LibraryError> {
        self.release_file_ref(file_id).await
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn materialize_release_file_for_test(
        &self,
        file_id: &str,
    ) -> Result<Vec<u8>, LibraryError> {
        let file = self.release_file_ref(file_id).await?;
        let lease = bae_store::lease_one(&self.files).await;
        Ok(self.records.read_release_file(file.id(), &lease).await?)
    }

    /// A library image's file as this device sees it, for tests that check
    /// what it holds.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn library_image_file_for_test(
        &self,
        id: &str,
        image_type: &LibraryImageType,
    ) -> Result<Option<coven::FileRef>, LibraryError> {
        Ok(self.records.library_image_file(id, image_type).await?)
    }

    /// Write `cover` as the cover of its release, for tests that need one
    /// without the import that makes it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn write_test_cover(&self, cover: bae_records::NewCover) -> Result<(), LibraryError> {
        self.records.write_cover(cover).await?;
        Ok(())
    }

    /// Write `bytes` as the image of an artist, for tests that need one
    /// without the import that makes it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn write_test_person_image(
        &self,
        image: &bae_records::DbPersonImage,
        bytes: &[u8],
    ) -> Result<(), LibraryError> {
        self.records.write_person_image(image, bytes).await?;
        Ok(())
    }

    /// Wait for every file of a release being pinned to be kept whole on
    /// this device.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn wait_for_kept_release_for_test(&self, release_id: &str) {
        let mut kept = self.records.subscribe_release_files_kept(release_id);
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            loop {
                let kept = kept.next_inline().await.expect("the query stays open").unwrap();
                if kept.values().all(|kept| *kept) {
                    break;
                }
            }
        })
        .await
        .expect("every kept file is whole here");
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn evict_file_for_test(&self, file: coven::FileId) -> Result<(), LibraryError> {
        Ok(self.store.evict_file(file).await?)
    }

    /// coven's record of the file a release file's row references, as this
    /// device reads it now: what coven's reads, pins and streams take. A
    /// row that is gone is an error.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn release_file_ref(
        &self,
        file_id: &str,
    ) -> Result<coven::FileRef, LibraryError> {
        let file = self
            .records
            .find_file_by_id(file_id)
            .await?
            .map(|row| row.file)
            .ok_or_else(|| LibraryError::Storage(format!("no release file {file_id}")))?;
        self.store.file_ref(file).await.map_err(|e| {
            LibraryError::Storage(format!("file reference for release file {file_id}: {e}"))
        })
    }

    /// Read through the same local-or-attached source used for playback.
    pub(crate) async fn read_release_file(&self, file: &DbFile) -> Result<Vec<u8>, LibraryError> {
        let lease = bae_store::lease_one(&self.files).await;
        Ok(self.records.read_release_file(file.file, &lease).await?)
    }

    /// The cover [`ImageRef`] for one release — its image id paired with the
    /// cover's version — or `None` when the release has no cover row.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn cover_ref(&self, release_id: &str) -> Result<Option<ImageRef>, LibraryError> {
        Ok(bae_records::cover_ref(release_id, self.records.cover_version(release_id).await?))
    }

    /// The files a pin of the release `release_id` keeps; `None` when the
    /// library holds no such release.
    pub(crate) async fn find_files_to_pin(
        &self,
        release_id: &str,
    ) -> Result<Option<Vec<DbFile>>, LibraryError> {
        let release = self.records.find_release_with_files(release_id).await?;
        Ok(release.map(|release| release.files))
    }

    /// coven's record of each of a release's `files`, which a pin keeps
    /// together: audio and companion files alike. Covers use their own cache
    /// budget and are never pinned.
    pub(super) async fn release_pinnable_files(
        &self,
        files: &[DbFile],
    ) -> Result<Vec<PinnableFile>, LibraryError> {
        let mut pinnable = Vec::with_capacity(files.len());
        for file in files {
            let reference = self.store.file_ref(file.file).await.map_err(|e| {
                LibraryError::Storage(format!("file reference for release file {}: {e}", file.id))
            })?;
            pinnable.push(PinnableFile {
                row_id: file.id.clone(),
                file: reference,
                bytes: file.file_size,
            });
        }
        Ok(pinnable)
    }
}

/// One file of a release's pinned set, with the plaintext byte size its row
/// records — what a pin fetches, and what the Downloads pane counts.
pub(super) struct PinnableFile {
    /// The release file's row id.
    pub(super) row_id: String,
    pub(super) file: coven::FileRef,
    pub(super) bytes: u64,
}

/// The bytes of a release's `files`, as their rows record their sizes: what a
/// pin or a move to this device counts down.
pub(crate) fn total_bytes(release_id: &str, files: &[DbFile]) -> Result<u64, LibraryError> {
    files.iter().try_fold(0u64, |total, file| {
        total.checked_add(file.file_size).ok_or_else(|| {
            LibraryError::Storage(format!("release {release_id}: byte total overflow"))
        })
    })
}

#[cfg(test)]
#[path = "coven_files_tests.rs"]
mod tests;
