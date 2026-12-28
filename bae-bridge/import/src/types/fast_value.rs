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
    /// How far a watched root's scan has got; keyed by the folder's path,
    /// and under `""` the sum over the roots that have scanned since none was
    /// scanning.
    FolderScanCount { count: BridgeFolderScanCount },
}

/// How many of the folders directly under a watched root its scan has read,
/// of those it listed, `listed` over zero. Mirrors `bae_import::FolderCount`,
/// with the share a ring fills.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeFolderScanCount {
    pub read: u32,
    pub listed: u32,
    /// `read` over `listed`, from 0 to 1.
    pub share: f64,
}
