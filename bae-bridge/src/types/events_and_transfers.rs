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

bae_diagnostics::kind_only_error!(name BridgeArtworkUnreadable);

/// An Activity line's bar, as the line's latest read left it.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeActivityBar {
    /// The share of the line's work done, from 0 to 1.
    Share { fraction: f64 },
    /// Nothing counts what the line waits for, as in a short sync pass: its
    /// bar moves back and forth. The Syncing changes line alone says so.
    Uncounted,
    /// Why the line's latest read failed. The line has no bar until it is
    /// read again.
    Failed { error: bae_bridge_shared::BridgeError },
}

/// A value core sends many times a second, as one key of a
/// `FastValueStream` holds it. A stream holds one variant for every key.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeFastValue {
    /// An Activity line's bar; keyed by the Activity line, under the key
    /// `BridgeActivityLine` gives it.
    ActivityBar { bar: BridgeActivityBar },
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
}

/// A line of the Activity panel with a bar, as the stream of the Activity bars
/// keys its bar. Each app asks `stream_key` for a line's key, and finds the
/// line a reported key names among the lines' keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeActivityLine {
    Uploads,
    Pins,
    MovingToThisDevice,
    SyncingChanges,
}

#[uniffi::export]
impl BridgeActivityLine {
    /// The key the stream of the Activity bars keeps this line's bar under:
    /// the line's number as decimal text, `"0"` for Uploading.
    pub fn stream_key(self) -> Vec<u8> {
        (self as u8).to_string().into_bytes()
    }
}
