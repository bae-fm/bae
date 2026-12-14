use super::*;

/// What one analyzer pass over an image read. Mirrors
/// `bae_import::extraction::ArtworkAnalysis`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeArtworkAnalysis {
    /// The payloads of the barcodes the detector found.
    pub barcodes: Vec<String>,
    /// The recognized text, one entry per visual line.
    pub text_lines: Vec<String>,
}

/// The platform's artwork analyzer: one synchronous pass per image reads both
/// barcodes and text. Core calls it on blocking tasks, several images at once.
#[uniffi::export(callback_interface)]
pub trait ArtworkAnalyzerCallback: Send + Sync {
    /// An image with nothing printed on it reads as empty; one that can't be
    /// decoded or prepared throws. `image` is the bytes of the image's file.
    fn analyze(&self, image: Vec<u8>) -> Result<BridgeArtworkAnalysis, BridgeArtworkUnreadable>;
}

/// An image the platform could not read at all.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BridgeArtworkUnreadable {
    #[error("{detail}")]
    Unreadable { detail: String },
}

/// A value core sends many times a second, as one key of a
/// `FastValueStream` holds it. A stream holds one variant for every key.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeFastValue {
    /// The share of a transfer line's batch bytes done, from 0 to 1; keyed
    /// by the Activity line, under the key `BridgeActivityLine` gives it.
    BatchShare { fraction: f64 },
    /// The parts of the playing track whose bytes this device holds; keyed
    /// by track, the playing one alone.
    TrackBuffered { buffered: BridgeTrackBuffered },
    /// How far through its step a running import is; keyed by candidate.
    ImportPercent { percent: u32 },
    /// How far an open of a library has come; a stream's one key, `""`,
    /// while the open runs a step.
    OpenProgress { progress: super::BridgeOpenProgress },
    /// How far a setup call has come; a stream's one key, `""`, while it
    /// runs a step.
    SetupProgress { progress: super::BridgeSetupProgress },
    /// The counted step a restore, a join or a device reset runs; a
    /// stream's one key, `""`, while it runs one.
    BootstrapStep { step: super::BridgeBootstrapStep },
    /// How far a storage setup has come; a stream's one key, `""`, while it
    /// runs a step.
    StorageSetupProgress { progress: super::BridgeStorageSetupProgress },
    /// The step a library's close or removal runs; a stream's one key, `""`,
    /// while it runs one.
    ClosingStep { progress: super::BridgeClosingProgress },
    /// How far a bulk action over an import list's selection has got; a
    /// stream's one key, `""`, while the action runs.
    #[cfg(desktop)]
    SelectionActionProgress { progress: super::BridgeSelectionActionProgress },
}
