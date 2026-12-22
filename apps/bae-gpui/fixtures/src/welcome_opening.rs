use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeOpenError, BridgeOpenProgress, BridgeOpenStep,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

pub fn opening_progress(step: BridgeOpenStep, done: u64, total: u64) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library");
    library.open_steps.push(BridgeOpenProgress::new(step, done, total));
    FakeBridgeHost::with_library(library)
}

pub fn locked_library() -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library");
    library.open = Err(BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The keyring is locked"),
    });
    FakeBridgeHost::with_library(library)
}

pub fn failed_library_open() -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library");
    library.open = Err(BridgeOpenError::Failed {
        error: BridgeError::diagnostic(
            BridgeErrorCategory::DatabaseBusy,
            "The device could not read the library",
        ),
    });
    FakeBridgeHost::with_library(library)
}
