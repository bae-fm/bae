//! Release domain operations for [`LibraryManager`].

use super::*;

impl LibraryManager {
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_audio_format_with_segments_for_test(
        &self,
        audio_format: &bae_records::DbAudioFormat,
        segments: &[bae_records::DbAudioSegment],
    ) -> Result<(), LibraryError> {
        self.records.insert_audio_format_with_segments_for_test(audio_format, segments).await?;
        Ok(())
    }

    /// Test-only: [`add_zeroed_file`] under the app directory.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn add_file(
        &self,
        file: &bae_records::NewReleaseFile,
        size: u64,
    ) -> Result<coven::FileId, LibraryError> {
        add_zeroed_file(&self.records, &self.app_dir.test_originals(), file, size).await
    }

    /// Test-only: seed a file row, its file staged on this device only from
    /// the original at `path`, as a local import stages it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn add_external_file_for_test(
        &self,
        file: &bae_records::NewReleaseFile,
        path: &std::path::Path,
    ) -> Result<coven::FileId, LibraryError> {
        Ok(self.records.insert_file_for_test(file, path).await?)
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_release_by_id(
        &self,
        release_id: &str,
    ) -> Result<Option<DbRelease>, LibraryError> {
        Ok(self.records.find_release_by_id(release_id).await?)
    }

    /// Test-only: seed a full album/release/tracks in one call. Production imports
    /// go through `finalize_import_atomic`.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_album_with_release_and_tracks(
        &self,
        album: &DbAlbum,
        album_people: &[bae_records::DbAlbumPerson],
        release: &DbRelease,
        mediums: &[bae_records::DbReleaseMedium],
        tracks: &[DbTrack],
        track_people: &[bae_records::DbTrackPerson],
    ) -> Result<(), LibraryError> {
        self.records
            .insert_album_with_release_and_tracks(
                album,
                album_people,
                release,
                mediums,
                tracks,
                track_people,
            )
            .await?;
        Ok(())
    }

    /// Test-only: seed a second release onto an already-inserted album.
    #[cfg(test)]
    pub async fn insert_release_with_tracks(
        &self,
        release: &DbRelease,
        mediums: &[bae_records::DbReleaseMedium],
        tracks: &[DbTrack],
        track_people: &[bae_records::DbTrackPerson],
    ) -> Result<(), LibraryError> {
        self.records.insert_release_with_tracks(release, mediums, tracks, track_people).await?;
        Ok(())
    }

    /// Every file of a release — audio files, and the metadata files (cover art,
    /// CUE sheets) that no track owns. Files belong to releases, not to albums or
    /// tracks; a track reaches its audio file through its `audio_segments`.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_files_for_release(
        &self,
        release_id: &str,
    ) -> Result<Vec<DbFile>, LibraryError> {
        Ok(self.records.get_files_for_release(release_id).await?)
    }

    /// Test-only: the album a release is a release of.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_album_id_for_release(&self, release_id: &str) -> Result<String, LibraryError> {
        self.records
            .find_album_id_for_release(release_id)
            .await?
            .ok_or_else(|| LibraryError::ReleaseMissing { release_id: release_id.to_string() })
    }

    /// Test-only: delete a release as the apps' service does.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn delete_release(&self, release_id: &str) -> Result<bool, LibraryError> {
        Ok(self.records.delete_requested_release(release_id).await?)
    }
}

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;

/// Test-only: seed a single file row, its file staged on this device only
/// from an original of `size` zero bytes written under `originals`, for a test
/// that doesn't read its bytes. Production inserts files only as part of an
/// import.
#[cfg(any(test, feature = "test-utils"))]
#[expect(
    clippy::disallowed_methods,
    reason = "file system: test-only, writes originals for a test, files coven does not own"
)]
pub(crate) async fn add_zeroed_file(
    records: &bae_records::Records,
    originals: &std::path::Path,
    file: &bae_records::NewReleaseFile,
    size: u64,
) -> Result<coven::FileId, LibraryError> {
    std::fs::create_dir_all(originals)?;
    let path = originals.join(&file.id);
    std::fs::File::create_new(&path)?.set_len(size)?;
    Ok(records.insert_file_for_test(file, &path).await?)
}
