use bae_gpui_bae_kit::{BridgeFolderCheck, BridgeIdentifyRun, BridgeIdentifyState};

/// What the Find online pane reads of an identify state, whichever way it settled.
pub trait IdentifyFacts {
    /// How many rows the signals' agreement left out of the matches, which the pane's
    /// disclosure counts.
    fn narrowed_out_count(&self) -> u32;
    /// The check against the folder the found release failed, which says why nothing was
    /// picked.
    fn folder_check(&self) -> Option<&BridgeFolderCheck>;
    /// Whether the offered rows are several pressings of one album, which the folder can be
    /// linked to with its pressing unknown.
    fn offers_shared_album(&self) -> bool;
    /// The run as its ledger, while there is one to lay out.
    fn run(&self) -> Option<&BridgeIdentifyRun>;
}

impl IdentifyFacts for BridgeIdentifyState {
    fn narrowed_out_count(&self) -> u32 {
        match self {
            Self::Triangulating { narrowed_out_count, .. }
            | Self::Found { narrowed_out_count, .. }
            | Self::Failed { narrowed_out_count, .. } => *narrowed_out_count,
            Self::Idle
            | Self::NotFoundAnywhere { .. }
            | Self::ManualOnly { .. }
            | Self::Error { .. } => 0,
        }
    }

    fn folder_check(&self) -> Option<&BridgeFolderCheck> {
        match self {
            Self::Found { folder_check, .. } => folder_check.as_ref(),
            Self::Idle
            | Self::Triangulating { .. }
            | Self::NotFoundAnywhere { .. }
            | Self::ManualOnly { .. }
            | Self::Error { .. }
            | Self::Failed { .. } => None,
        }
    }

    fn offers_shared_album(&self) -> bool {
        match self {
            Self::Found { offers_shared_album, .. } | Self::Failed { offers_shared_album, .. } => {
                *offers_shared_album
            }
            Self::Idle
            | Self::Triangulating { .. }
            | Self::NotFoundAnywhere { .. }
            | Self::ManualOnly { .. }
            | Self::Error { .. } => false,
        }
    }

    fn run(&self) -> Option<&BridgeIdentifyRun> {
        match self {
            Self::Triangulating { run, .. } => Some(run),
            Self::Found { run, .. }
            | Self::NotFoundAnywhere { run }
            | Self::ManualOnly { run, .. }
            | Self::Failed { run, .. } => run.as_ref(),
            Self::Idle | Self::Error { .. } => None,
        }
    }
}
