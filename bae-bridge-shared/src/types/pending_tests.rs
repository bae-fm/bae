use super::*;

/// A write waiting for its circle's data to be raised to this version says
/// so; any other prerequisite reads as waiting for earlier changes.
#[test]
fn a_write_waiting_for_a_reload_or_a_catch_up_names_the_wait() {
    let key = |prerequisite| {
        BridgePendingReason::from_core(coven::PendingReason::Waits(prerequisite), None).key
    };
    assert_eq!(
        key(coven::Prerequisite::Reload(coven::Audience::Store)),
        "core.pending.reason.waits"
    );
    assert_eq!(key(coven::Prerequisite::SequenceCatchUp), "core.pending.reason.waits");
}
