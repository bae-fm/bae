//! Every part of a release editor for one form, read once, for the tests that
//! check what the editor shows as a whole.

use super::*;

/// Every part of a release editor for one form of a release the library
/// holds, as its live reads first answer it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseEditParts {
    pub cover: Option<bae_records::ImageRef>,
    pub source_audio: Option<bae_records::source_audio::SourceAudioSummary>,
    pub records: Option<Vec<bae_catalogs::records::ReleaseRecord>>,
    pub album_people: Option<bae_import::ArtistField>,
    pub sides: Option<Vec<bae_import::TrackTableSide>>,
    pub files: Option<Vec<bae_import::MappingFileRow>>,
    pub images: Option<Vec<bae_import::ReleaseImage>>,
    pub album: bae_import::DraftAlbum,
    pub files_to_read: Option<Vec<String>>,
}

/// The first value `read` answers for `form`.
async fn first<Part: Send + 'static>(
    read: LiveReleaseEditPart<Part>,
    form: &bae_import::ReleaseEditForm,
) -> Part {
    read.set(Some(form.clone())).expect("the part takes the form");
    let part = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, read.next())
        .await
        .expect("the part answers")
        .expect("the part reads");
    read.cancel().await;
    part
}

impl LibraryManager {
    /// Every part of the editor of `form`, each read once.
    pub async fn release_edit_parts(&self, form: &bae_import::ReleaseEditForm) -> ReleaseEditParts {
        let head = first(self.subscribe_release_edit_head(), form)
            .await
            .expect("the library holds the release");
        ReleaseEditParts {
            cover: head.cover,
            source_audio: head.source_audio,
            records: head.records,
            album_people: first(self.subscribe_release_edit_album_artists(), form).await,
            sides: first(self.subscribe_release_edit_tracks(), form).await,
            files: first(self.subscribe_release_edit_files(), form).await,
            images: first(self.subscribe_release_edit_images(), form).await,
            album: first(self.subscribe_release_edit_filed_album(), form)
                .await
                .expect("the release has a filing album"),
            files_to_read: first(self.subscribe_release_edit_files_to_read(), form).await,
        }
    }
}
