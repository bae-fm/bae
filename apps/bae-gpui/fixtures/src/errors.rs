//! The library boards' grid with a core that fails the commands the error boards report.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgePlayOutcome, BridgeReleaseStorageState,
};
use bae_gpui_fake_core::{FakeLibrary, FakeStorage};

use crate::{
    album,
    library::{albums, listing, Listing},
};

/// Why core could not reach the cloud on the error boards.
fn unreachable_cloud() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Network, "dns error: failed to lookup address")
}

/// The library over which the error boards draw.
pub fn grid() -> FakeLibrary {
    listing(Listing { albums: albums(), ..Listing::default() })
}

/// The grid's library, whose every play answers `answer`.
fn playing_answers(answer: Result<BridgePlayOutcome, BridgeError>) -> FakeLibrary {
    let mut library = grid();
    library.play = Some(answer);
    library
}

/// The library whose plays fail to reach the cloud.
pub fn play_fails() -> FakeLibrary {
    playing_answers(Err(unreachable_cloud()))
}

/// The library whose plays find no track.
pub fn nothing_to_play() -> FakeLibrary {
    playing_answers(Ok(BridgePlayOutcome::NothingToPlay))
}

/// The library whose open album's release is in the cloud and unpinned, and whose core refuses
/// to pin it because it cannot reach the cloud.
pub fn pin_fails() -> FakeLibrary {
    let mut library = grid();
    library.albums.page = Some(Arc::new(album::page()));
    library.answer_downloads(|answers| answers.pin = Some(Err(unreachable_cloud())));
    library.storage = Some(Arc::new(|storage: &mut FakeStorage| {
        let state = BridgeReleaseStorageState::InStorage { pinned: false };
        storage.release_band = Some(album::storage::resting(state));
        storage.release_files = Some(Vec::new());
    }));
    library
}
