use super::*;
use bae_bridge_shared::BridgePendingReason;

/// A joined device whose admission the library refused was never in it; its
/// records say it was removed, as coven shows it (coven §13.2), and a change
/// it asked for stopped as a removal stops one.
#[test]
fn a_refused_admission_reads_as_a_removal() {
    let key = |reason| BridgePendingReason::from_core(reason, None).key;
    assert_eq!(
        key(coven::PendingReason::Removed(coven::Removal::NeverAdmitted)),
        key(coven::PendingReason::Removed(coven::Removal::Device))
    );
    assert_eq!(
        BridgeDeviceStop::from_core(coven::DeviceStop::Removed(coven::Removal::NeverAdmitted)),
        BridgeDeviceStop::Removed
    );
}
