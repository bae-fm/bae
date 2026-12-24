//! One action of core's offers, as the list's menu and the pane for several folders show it.

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeCandidateActionGroup, BridgeSelectionOffer, BridgeSelectionSummary,
};

/// One action the selection or one row's menu offers, the number shown beside it, and whether it
/// can run now. Core sends these for the pane a selection opens and for the list's menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportCandidateActionOffer {
    pub action: BridgeCandidateAction,
    /// The number shown beside the action: how many rows it runs on.
    pub applicable: u64,
    pub enabled: bool,
    /// The group the action is listed in.
    pub group: BridgeCandidateActionGroup,
    /// The row a row's menu offers the action for; none when the selection offers it.
    pub row_key: Option<Vec<u8>>,
}

impl ImportCandidateActionOffer {
    /// One of core's offers, for the row at `row_key` or, with none, for the selection.
    pub fn new(offer: &BridgeSelectionOffer, row_key: Option<Vec<u8>>) -> Self {
        let &BridgeSelectionOffer { action, count, enabled, group } = offer;
        Self { action, applicable: count, enabled, group, row_key }
    }

    /// What the selection offers, as core's summary of it says.
    pub fn selection(summary: &BridgeSelectionSummary) -> Vec<Self> {
        summary.offers.iter().map(|offer| Self::new(offer, None)).collect()
    }

    /// Whether the action replaces what a person may have chosen, so a surface asks before it
    /// runs.
    pub fn needs_confirmation(&self) -> bool {
        match self.action {
            BridgeCandidateAction::ResetToFileMetadata | BridgeCandidateAction::ClearMetadata => {
                true
            }
            BridgeCandidateAction::Import
            | BridgeCandidateAction::Identify
            | BridgeCandidateAction::CancelIdentification
            | BridgeCandidateAction::CancelImport
            | BridgeCandidateAction::RetryIdentification
            | BridgeCandidateAction::Combine
            | BridgeCandidateAction::Separate
            | BridgeCandidateAction::Skip
            | BridgeCandidateAction::Restore
            | BridgeCandidateAction::RevealFolder => false,
        }
    }
}
