//! The records of a release editor's head, images and save.

use bae_bridge_shared::{
    BridgeCoverKey, BridgeGallerySource, BridgeImageRef, BridgeReleaseRecord,
    BridgeSourceAudioSummary,
};
use url::Url;

// The editor's head contains types that the shared crate declares for uniffi.
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);
uniffi::use_remote_type!(bae_bridge_shared::Url);

/// One image bae can show among a library release's files. Mirror of
/// `bae_import::ReleaseImage`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseImage {
    /// The id the library reads the file by.
    pub file_id: String,
    /// The file's own name, past the folders above it.
    pub name: String,
    /// Where the library reads the image's bytes from.
    pub source: BridgeGallerySource,
    /// What names the image in the Change cover picker, which opens at it.
    pub key: BridgeCoverKey,
}

/// What a release editor's save returns: the album the release is on after
/// the save, and the form opened on what the save wrote, which the editor
/// holds from then on.
#[derive(uniffi::Record)]
pub struct BridgeReleaseEditSaved {
    pub album_id: String,
    pub form: std::sync::Arc<crate::BridgeReleaseEditForm>,
}

/// The head of a library release's editor, beside the form it holds, which the
/// editor draws itself (`BridgeReleaseEditForm::edit`): the release's cover as
/// it is now, the summary of its audio as the form lays it out, the catalogs
/// that describe the release the form holds and the page its Discogs data
/// notice opens. Mirrors
/// `bae_import::ReleaseEditHead`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseEditHead {
    pub cover: Option<BridgeImageRef>,
    pub source_audio: Option<BridgeSourceAudioSummary>,
    /// The catalogs that describe the release the form holds, the applied
    /// one first; `None` when none does.
    pub records: Option<Vec<BridgeReleaseRecord>>,
    /// The page the editor's Discogs data notice opens, when it shows one.
    pub discogs_page: Option<Url>,
}

mirror_struct! {
    BridgeReleaseImage = bae_import::ReleaseImage,
    from_core: pub(crate) fn,
    fields: { file_id, name, source: (BridgeGallerySource), key: (BridgeCoverKey) },
}

mirror_struct! {
    BridgeReleaseEditHead = bae_import::ReleaseEditHead,
    from_core: pub(crate) fn,
    fields: {
        cover,
        source_audio: (opt BridgeSourceAudioSummary),
        records: (opt each BridgeReleaseRecord),
        discogs_page,
    },
}
