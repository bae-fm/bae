//! The values core sends many times a second about imports.

/// A value of an import stream, as one key holds it. A stream holds one
/// variant for every key.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeImportFastValue {
    /// How far through its step a running import is; keyed by candidate.
    ImportPercent { percent: u32 },
    /// How far a bulk action over an import list's selection has got; a
    /// stream's one key, `""`, while the action runs.
    SelectionActionProgress { progress: super::BridgeSelectionActionProgress },
}
