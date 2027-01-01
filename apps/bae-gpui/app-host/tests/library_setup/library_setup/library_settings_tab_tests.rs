use bae_gpui_bae_kit::{BridgeBeforeRemoval, BridgeLibraryState, BridgeStorageLocation};
use bae_gpui_bae_kit_services::RemovalLoss;
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_services::library_removal_confirmation::LibraryRemovalConfirmation;

use crate::test_strings::english;

#[gpui::test]
fn variants_differ() {
    let message = |storage| {
        let mut library = FakeLibrary::new("library-1").library.clone();
        library.state = BridgeLibraryState::Openable { storage };
        LibraryRemovalConfirmation::message(
            &library,
            &RemovalLoss::Counted(BridgeBeforeRemoval { holds_unsent: false, computer_away: None }),
            &english(),
        )
    };
    let synced = message(Some(BridgeStorageLocation::S3 {
        bucket: "music-library".into(),
        region: "us-east-1".into(),
        endpoint: None,
        profile: None,
    }));
    let local = message(None);
    assert!(!synced.is_empty());
    assert!(!local.is_empty());
    assert_ne!(synced, local);
}
