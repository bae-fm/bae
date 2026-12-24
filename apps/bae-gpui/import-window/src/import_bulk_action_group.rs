//! The groups a selection's actions are listed in.

use bae_gpui_bae_kit::BridgeCandidateAction;

/// A group of actions, in the order a row's menu and the pane for several folders draw them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ImportBulkActionGroup {
    Importing,
    Metadata,
    Placement,
    Folder,
}

impl ImportBulkActionGroup {
    pub(crate) const ALL: [Self; 4] =
        [Self::Importing, Self::Metadata, Self::Placement, Self::Folder];

    pub(crate) fn actions(self) -> &'static [BridgeCandidateAction] {
        use BridgeCandidateAction::*;
        match self {
            Self::Importing => &[Import, CancelImport, Combine, Separate],
            Self::Metadata => &[
                Identify,
                CancelIdentification,
                RetryIdentification,
                ResetToFileMetadata,
                ClearMetadata,
            ],
            Self::Placement => &[Skip, Restore],
            Self::Folder => &[RevealFolder],
        }
    }
}
