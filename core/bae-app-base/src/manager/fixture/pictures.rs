//! A fixture release's image files, which its gallery shows.

use super::*;
use bae_records::{NewReleaseFile, NewReleasePreview, SeededPicture};

impl LibraryManager {
    /// Add the JPEG files at `pictures` to the release `seeded`,
    /// which has tracks, added at `added`, each with a small JPEG copy as its
    /// preview.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: a debug UI test's fixture files, which no library holds"
    )]
    pub(super) async fn seeded_pictures(
        &self,
        pictures: &[PathBuf],
        seeded: &mut SeededRelease,
        added: time::UtcDateTime,
    ) -> Result<(), LibraryFixtureError> {
        // The fixture reads its files one at a time in one place.
        let lease = bae_store::lease_one(&self.files).await;
        for path in pictures {
            let invalid = |detail: &str| {
                LibraryFixtureError::Invalid(format!("the picture {}: {detail}", path.display()))
            };
            if seeded.tracks.is_empty() {
                return Err(invalid("is on a release with no tracks"));
            }
            let file_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| invalid("names no file"))?;
            let file = NewReleaseFile::new(
                &seeded.release.id,
                file_name,
                bae_util::content_type::ContentType::Jpeg,
                bae_records::ReleaseFileRole::Artwork,
                self.ids.new_id().to_string(),
                added,
            );
            let original = coven::prepare_user_file(path, &lease, |_| {})
                .await
                .map_err(|error| invalid(&error.to_string()))?;
            let source = path.clone();
            let bytes = self
                .diagnostics
                .blocking("read a fixture picture", move || {
                    let bytes = std::fs::read(&source).map_err(|error| error.to_string())?;
                    bae_util::stored_image::stored_jpeg(&bytes)
                })
                .await
                .map_err(|task| invalid(&task.to_string()))?
                .map_err(|error| invalid(&error))?;
            let preview = NewReleasePreview {
                release_file_id: file.id.clone(),
                bytes,
                content_type: bae_util::content_type::ContentType::Jpeg,
            };
            seeded.pictures.push(SeededPicture { file, original, preview });
        }
        Ok(())
    }
}
