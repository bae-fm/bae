use bae_bridge::BridgeActivityLine;
use bae_bridge_shared::BridgeReleaseStorageAction;

use super::{strings, BridgeText, StorageActionWords};

#[test]
fn action_label() {
    assert_eq!(
        BridgeReleaseStorageAction::MoveToThisDevice.label(&strings("en-US")),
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

#[test]
fn activity_line() {
    assert_eq!(
        BridgeActivityLine::MovingToThisDevice.text(&strings("en-US")),
        "Moving to This computer"
    );
}
