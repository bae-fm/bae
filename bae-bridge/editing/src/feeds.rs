//! The fast values of release editing: how far each save that measures audio
//! has got.

use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_bridge_shared::fast_value_stream::{deliver_until, feed};

use crate::BridgeEditing;

bae_bridge_shared::fast_value_stream! {
    ReleaseSaveShareStream => f64, change: ReleaseSaveShareChange
}

#[uniffi::export]
impl BridgeEditing {
    /// Write the share of its audio each running release save has measured,
    /// from 0 to 1, into a stream keyed by release id. A save that measures no
    /// audio, or is still reading its sheets, has no key.
    pub fn feed_release_save_shares(&self) -> Arc<ReleaseSaveShareStream> {
        let library = self.library.clone();
        ReleaseSaveShareStream::over(feed(
            self.runtime.clone(),
            |stop, writes| {
                let feeding = async move { writes(&library).await };
                deliver_until(&self.library, self.library.diagnostics().clone(), stop, feeding);
            },
            |library: &OpenLibrary, writer| {
                let mut shares = library.release_editor().watch_save_measurements();
                async move {
                    loop {
                        writer.reset(
                            shares
                                .shares()
                                .into_iter()
                                .map(|(release_id, share)| (release_id.into_bytes(), share))
                                .collect(),
                        );
                        if shares.changed().await.is_err() {
                            return;
                        }
                    }
                }
            },
        ))
    }
}
