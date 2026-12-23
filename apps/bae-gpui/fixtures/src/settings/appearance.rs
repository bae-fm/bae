//! Libraries whose Appearance pane shots draw.

use bae_gpui_bae_kit::{BridgeSyncStatusWord, BridgeSyncTone};
use bae_gpui_fake_core::{sync_shown, FakeBridgeHost, FakeLibrary};

/// A library whose sync is in `status`, drawn in `tone`.
pub fn sync_state(status: BridgeSyncStatusWord, tone: BridgeSyncTone) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    library.sync_shown = sync_shown(status, tone);
    FakeBridgeHost::with_library(library)
}
