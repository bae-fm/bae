use crate::{BridgeSetupProgress, BridgeStorageSetupProgress};

/// What a setup call is doing now: a step of its own, or a step coven runs as the call sets the
/// library's storage up.
#[derive(Clone, Debug, PartialEq)]
pub enum SetupLine {
    Step(BridgeSetupProgress),
    Storage(BridgeStorageSetupProgress),
}
