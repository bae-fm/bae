use std::{future::Future, path::Path, sync::Arc};

use bae_gpui_bae_kit::{path_bytes, BridgeError, BridgeTransfers};

/// Single-track save to a chosen output path under a preset.
pub trait TrackSave: Send + Sync + 'static {
    fn save_track(
        self: Arc<Self>,
        track: String,
        destination: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<Self>;

    /// The default filename stem (no extension) the save panel fills in for a track, which core
    /// renders from the library's one filename pattern, the same in every format.
    fn suggested_name(
        self: Arc<Self>,
        track: String,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static;
}

impl TrackSave for BridgeTransfers {
    fn save_track(
        self: Arc<Self>,
        track: String,
        destination: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<> {
        BridgeTransfers::save_track(self, track, path_bytes(destination), preset)
    }

    async fn suggested_name(self: Arc<Self>, track: String) -> Result<String, BridgeError> {
        self.save_track_suggested_name(track).await
    }
}
