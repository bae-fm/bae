//! The `feed_*` calls: each hands back a stream of values core sends many
//! times a second, built in [`crate::screens`], and runs the feed that writes
//! it as the library's work, until the host cancels or drops the stream or the
//! library closes. These are the only calls that carry such values to a host.

use std::sync::Arc;

use crate::screens::TransfersFastValueStream;
use crate::types::{BridgeMoveToThisDeviceFeeds, BridgeOutboxFeeds};
use crate::BridgeTransfers;
#[cfg(desktop)]
use bae_bridge_shared::fast_value_stream::feed;
use bae_bridge_shared::fast_value_stream::Writes;
#[cfg(desktop)]
use bae_bridge_shared::share_stream::{share_stream, ShareStream};

impl BridgeTransfers {
    /// Where a stream's feed runs: as the library's work, until the stream
    /// is cancelled or dropped or the library closes.
    fn run_feed(
        &self,
    ) -> impl FnOnce(bae_app_base::CancellationToken, Writes<bae_app_base::OpenLibrary>) + '_ {
        |stop, writes| self.services.deliver_until(stop, writes)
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

    /// Write the share of its file each running save of one track has
    /// written or encoded, from 0 to 1, into a stream keyed by track id. A
    /// track with no save running has no key.
    pub fn feed_track_save_shares(&self) -> Arc<ShareStream> {
        share_stream(feed(
            self.runtime.clone(),
            self.run_feed(),
            |library: &bae_app_base::OpenLibrary, writer| {
                let mut saves = library.transfers().watch_track_saves();
                async move {
                    loop {
                        writer.reset(
                            saves
                                .shares()
                                .into_iter()
                                .map(|(track_id, share)| (track_id.into_bytes(), share))
                                .collect(),
                        );
                        if saves.changed().await.is_err() {
                            return;
                        }
                    }
                }
            },
        ))
    }
}
