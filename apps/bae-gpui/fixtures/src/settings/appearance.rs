//! Libraries whose Appearance pane shots draw.

use bae_gpui_bae_kit::BridgeSyncTone;
use bae_gpui_fake_core::{sync_shown, FakeBridgeHost, FakeLibrary};

/// A library whose sync state is worded by `status_key` and drawn in `tone`.
pub fn sync_state(status_key: &str, tone: BridgeSyncTone) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    library.sync_shown = sync_shown(status_key, tone);
    FakeBridgeHost::with_library(library)
}
