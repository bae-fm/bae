//! The `feed_*` calls: each hands back a stream of values core sends many
//! times a second, built in [`crate::screens`], and runs the feed that writes
//! it as the library's work, until the host cancels or drops the stream or the
//! library closes. These are the only calls that carry such values to a host.

use std::sync::Arc;

use crate::screens::TransfersFastValueStream;
use crate::types::{BridgeMoveToThisDeviceFeeds, BridgeOutboxFeeds};
use crate::{BridgeTransfers, TransfersServices};
use bae_bridge_shared::fast_value_stream::{deliver_until, Writes};

impl BridgeTransfers {
    /// Where a stream's feed runs: as the library's work, until the stream
    /// is cancelled or dropped or the library closes.
    fn run_feed(
        &self,
    ) -> impl FnOnce(bae_app_base::CancellationToken, Writes<TransfersServices>) + '_ {
        |stop, writes| {
            let services = self.services.clone();
            let library = &self.services.library;
            deliver_until(library, library.diagnostics().clone(), stop, async move {
                writes(&services).await
            });
        }
    }
}

#[uniffi::export]
impl BridgeTransfers {
    /// Write how far each release with files being sent has got, and how
    /// fast its files go, into one stream by release id, and the files being
    /// sent together into another, both from one read of the outbox.
    pub fn feed_outbox_transfers(&self) -> BridgeOutboxFeeds {
        crate::screens::outbox_transfer_feeds(self.runtime.clone(), self.run_feed())
    }

    /// Write the share of each file being sent its object has moved into
    /// a stream by file id.
    pub fn feed_upload_file_shares(&self) -> Arc<TransfersFastValueStream> {
        crate::screens::upload_file_shares(self.runtime.clone(), self.run_feed())
    }

    /// Write the share of each file being downloaded to keep whole its
    /// object has moved into a stream by file id.
    pub fn feed_pin_file_shares(&self) -> Arc<TransfersFastValueStream> {
        crate::screens::pin_file_shares(self.runtime.clone(), self.run_feed())
    }

    /// Write how far each pinning release has come into a stream by release
    /// id: its bytes and rate.
    pub fn feed_download_transfers(&self) -> Arc<TransfersFastValueStream> {
        crate::screens::download_transfers(self.runtime.clone(), self.run_feed())
    }

    /// Write the bytes of each release moving to this device and of its
    /// current file, by release id, and the share of each file, by file id.
    /// Both streams follow the same read of the active download.
    pub fn feed_move_to_this_device_transfers(&self) -> BridgeMoveToThisDeviceFeeds {
        crate::screens::move_to_this_device_transfers(self.runtime.clone(), self.run_feed())
    }
}

// Gated on the target, not on `desktop`: bae-transfers gates `mod export` itself on
// the target.
#[cfg(desktop)]
#[uniffi::export]
impl BridgeTransfers {
    /// Write each exporting release's percent into a stream by release id.
    pub fn feed_export_percents(&self) -> Arc<TransfersFastValueStream> {
        crate::screens::export_percents(self.runtime.clone(), self.run_feed())
    }
}
