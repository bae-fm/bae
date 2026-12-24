//! Libraries whose Transfers pane shots draw.

use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

/// A library whose uploads the person paused.
pub fn uploads_paused() -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    library.seed.as_mut().expect("the fake library has a seed").uploads_paused = true;
    FakeBridgeHost::with_library(library)
}
