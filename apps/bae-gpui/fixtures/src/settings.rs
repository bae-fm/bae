//! Libraries whose Settings window shots and tests draw, with one file for what
//! each pane adds.

pub mod appearance;
pub mod automation;
pub mod devices;
pub mod import;
pub mod kept_library;
pub mod library;
pub mod people;
pub mod playback;
pub mod save_as;
pub mod storage;
pub mod subsonic;
pub mod sync_page;
pub mod sync_setup;
pub mod transfers;

use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

/// A device with a library open, which has no storage set up.
pub fn library() -> FakeBridgeHost {
    FakeBridgeHost::with_library(FakeLibrary::new("library-1"))
}
