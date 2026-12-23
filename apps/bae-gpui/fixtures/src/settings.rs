//! Libraries whose Settings window shots and tests draw.

use bae_gpui_bae_kit::{BridgeSyncShown, BridgeSyncStatusWord, BridgeSyncTone};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

/// A device with a library open, which has no storage set up.
pub fn library() -> FakeBridgeHost {
    FakeBridgeHost::with_library(FakeLibrary::new("library-1"))
}

/// A library whose sync is in `status`, drawn in `tone`.
pub fn sync_state(status: BridgeSyncStatusWord, tone: BridgeSyncTone) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    library.sync_shown = BridgeSyncShown {
        status,
        status_key: status.key().into(),
        short_status_key: status.short_key().into(),
        tone,
        cause: None,
        fix: None,
        last_synced: None,
    };
    FakeBridgeHost::with_library(library)
}
