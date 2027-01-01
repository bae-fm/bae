use bae_bridge_shared::BridgeReleaseStorageAction;

use super::{strings, StorageActionWords};
use crate::LibraryHome;

#[test]
fn action_label() {
    assert_eq!(
        BridgeReleaseStorageAction::MoveToThisDevice.label(&LibraryHome::Cloud, &strings("en-US")),
        "Move to This computer…"
    );
}

#[test]
fn running_label() {
    assert_eq!(
        BridgeReleaseStorageAction::MoveToThisDevice.transfer_label(&strings("en-US")),
        "Moving to This computer…"
    );
}
