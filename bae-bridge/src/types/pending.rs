use bae_bridge_shared::BridgePendingReason;

/// Why a file in the upload queue or an invite's work waits.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePendingWait {
    pub reason: BridgePendingReason,
}
impl BridgePendingWait {
    pub(crate) fn from_core(wait: bae_sync_status::PendingWait) -> Self {
        Self { reason: BridgePendingReason::from_core(wait.reason, wait.cause) }
    }
}

#[cfg(test)]
#[path = "pending_tests.rs"]
mod tests;
