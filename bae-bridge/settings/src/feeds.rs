//! The fast value of the settings screens: how far the deletion of the data
//! from before a reset has got.

use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_bridge_shared::fast_value_stream::{deliver_until, feed};

use crate::BridgeSettings;

bae_bridge_shared::fast_value_stream! {
    BeforeResetDeletionStream => f64, change: BeforeResetDeletionChange
}

#[uniffi::export]
impl BridgeSettings {
    /// Write the share of their files that the running deletion of the data
    /// from before a reset has deleted, from 0 to 1, into a stream of one
    /// value. It holds none while no deletion runs, and until the running one
    /// has counted its files.
    pub fn feed_before_reset_deletion(&self) -> Arc<BeforeResetDeletionStream> {
        let library = self.library.clone();
        BeforeResetDeletionStream::over(feed(
            self.runtime.clone(),
            |stop, writes| {
                let feeding = async move { writes(&library).await };
                deliver_until(&self.library, self.library.diagnostics().clone(), stop, feeding);
            },
            |library: &OpenLibrary, writer| {
                let mut shares = library.manager().watch_before_reset_deletion();
                async move {
                    loop {
                        match shares.share() {
                            Some(share) => writer.set_only(share),
                            None => writer.remove_only(),
                        }
                        if shares.changed().await.is_err() {
                            return;
                        }
                    }
                }
            },
        ))
    }
}
