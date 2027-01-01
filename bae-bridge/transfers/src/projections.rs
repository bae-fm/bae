//! The transfer records built from what core says of a transfer.

impl crate::types::BridgeUploadBar {
    pub(super) fn from_core(bar: bae_transfers::UploadBar) -> Self {
        Self { bytes_done: bar.bytes_done, bytes_total: bar.bytes_total, fraction: bar.fraction() }
    }
}

mirror_struct! {
    crate::types::BridgeUploadTransfer = bae_transfers::UploadTransfer,
    from_core: pub(crate) fn,
    fields: { bar: (opt crate::types::BridgeUploadBar), throughput_bps },
}

mirror_struct! {
    crate::types::BridgeReleaseUploadTransfer = bae_transfers::ReleaseUploadTransfer,
    from_core: pub(crate) fn,
    fields: { bar: (crate::types::BridgeUploadBar), throughput_bps },
}

mirror_struct! {
    crate::types::BridgeDownloadTransferProgress = bae_transfers::DownloadTransferProgress,
    from_core: pub(crate) fn,
    fields: { bytes_done, bytes_total, fraction, throughput_bps },
}

impl crate::types::BridgeMoveToThisDeviceProgress {
    pub(crate) fn from_core(progress: bae_transfers::MoveToThisDeviceTransferProgress) -> Self {
        Self {
            file: progress.file.map(|file| crate::types::BridgeMoveToThisDeviceFileProgress {
                bytes_done: file.bytes_done,
                bytes_total: file.bytes_total,
            }),
            bytes_done: progress.bytes_done,
            bytes_total: progress.bytes_total,
            fraction: progress.fraction,
        }
    }
}

impl crate::types::BridgeDownloadState {
    pub(crate) fn from_core(step: bae_transfers::DownloadStep) -> Self {
        use bae_transfers::DownloadStep;
        match step {
            DownloadStep::Queued => Self::Queued,
            DownloadStep::Running => Self::Active,
            DownloadStep::Waiting(original) => Self::Waiting {
                original: bae_bridge_shared::BridgeAwaitedOriginal::from_core(original),
            },
            DownloadStep::Failed { error } => {
                Self::Failed { error: bae_bridge_shared::BridgeError::from_core(error) }
            }
        }
    }
}

#[cfg(desktop)]
impl crate::types::BridgeOutputState {
    pub(crate) fn from_core(state: bae_transfers::OutputPhase) -> Self {
        use crate::types::BridgeOutputState;
        use bae_transfers::OutputPhase;
        match state {
            OutputPhase::Queued => BridgeOutputState::Queued,
            OutputPhase::Active { progress: () } => BridgeOutputState::Active,
            OutputPhase::Failed { error } => BridgeOutputState::Failed {
                error: bae_bridge_shared::BridgeError::from_core(error),
            },
        }
    }
}
