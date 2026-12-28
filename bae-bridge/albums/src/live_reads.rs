mod album_selection;
mod detail;
#[cfg(desktop)]
mod release_files;
mod release_gallery;

use bae_app_base::LibraryManager;
use bae_store::live_query::LiveRead;

pub(crate) use album_selection::{AlbumSelectionSnapshot, LiveAlbumSelection};
pub use detail::{subscribe_album_head, subscribe_release_storage_band};
pub(crate) use detail::{
    subscribe_album_release, subscribe_album_release_choices, subscribe_album_track_list,
    subscribe_lacked_album, subscribe_lacked_album_title, subscribe_release_details,
    subscribe_track_credits,
};
#[cfg(desktop)]
pub(crate) use release_files::*;
pub(crate) use release_gallery::*;

/// A live read of one release's files in one order. The release and order
/// change in place through
/// [`LiveRead::set`]; `None` reads
/// nothing.
#[cfg(desktop)]
pub(crate) type LiveReleaseFiles = LiveRead<
    Option<crate::types::BridgeReleaseFilesRequest>,
    crate::types::BridgeReleaseFilesSnapshot,
>;

/// A live read of a release's gallery: the pictures of its files, its embedded
/// pictures and its catalogs, each with the request it answers. The request
/// changes in place through [`LiveRead::set`]; `None` reads nothing.
pub(crate) type LiveReleaseGallery = LiveRead<
    Option<crate::types::BridgeReleaseGalleryRequest>,
    crate::types::BridgeReleaseGallerySnapshot,
>;
