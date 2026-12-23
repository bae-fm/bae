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

/// A transfer line's bar, as the line's latest read left it.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeActivityBar {
    /// The share of the line's batch bytes done, from 0 to 1.
    Share { fraction: f64 },
    /// Why the line's latest read failed. The line has no share until it is
    /// read again.
    Failed { error: bae_bridge_shared::BridgeError },
}

/// A value core sends many times a second, as one key of a
/// `FastValueStream` holds it. A stream holds one variant for every key.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeFastValue {
    /// A transfer line's bar; keyed by the Activity line, under the key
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

/// A transfer line of the Activity panel, as the stream of the Activity bars
/// keys its bar: under the line's number as decimal text, `"0"` for
/// Uploading. The GPUI app calls `stream_key`. The Swift and Kotlin apps,
/// whose generated enum has no such method, build the key from the line's
/// number. So no app spells a key of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[repr(u8)]
pub enum BridgeActivityLine {
    Uploads = 0,
    Pins = 1,
    MovingToThisDevice = 2,
}

impl BridgeActivityLine {
    /// The key the stream of the Activity bars holds this line's bar under.
    pub fn stream_key(self) -> Vec<u8> {
        (self as u8).to_string().into_bytes()
    }
}
