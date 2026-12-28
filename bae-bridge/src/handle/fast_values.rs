//! `AppHandle`'s `feed_*` calls: each hands back a stream of values core
//! sends many times a second, built in [`crate::screens`], and runs the feed
//! that writes it as the library's work, until the host cancels or drops the
//! stream or the library closes. These are the only calls that carry such
//! values to a host.

use std::sync::Arc;

use super::*;
use crate::screens::FastValueStream;
use bae_app_base::OpenLibrary;
use bae_bridge_shared::fast_value_stream::{feed, StreamWriter};
use bae_bridge_shared::share_stream::{share_stream, ShareStream};
use bae_bridge_shared::{BridgeCoverImageSource, BridgePictureSlot};
use bae_util::running_shares::ShareWatch;

impl AppHandle {
    /// Where a stream's feed runs: as the library's work, until the stream
    /// is cancelled or dropped or the library closes.
    fn run_feed(
        &self,
    ) -> impl FnOnce(
        bae_app_base::CancellationToken,
        bae_bridge_shared::fast_value_stream::Writes<bae_app_base::OpenLibrary>,
    ) + '_ {
        |stop, writes| self.deliver_until(stop, writes)
    }
}

#[uniffi::export]
impl AppHandle {
    /// Write each Activity line's bar into a stream by line, under the key
    /// `BridgeActivityLine` gives it: the share of the line's work done, that
    /// nothing counts it, or why the line's latest read failed. A line's
    /// failed read leaves the other lines' bars.
    pub fn feed_activity_bars(&self) -> Arc<FastValueStream> {
        crate::screens::activity_bars(self.runtime.clone(), self.run_feed())
    }

    /// Write how far the read of the picture a viewer shows from `source` in
    /// `slot` has got, from 0 to 1, into a stream of one value: the share of
    /// the stored file's bytes, or of the catalog image's download, whoever
    /// reads it. The stream holds no value while nothing fetches the picture,
    /// as while this device has its file, for a download whose host states no
    /// length, and for the pictures of an import folder and those in its
    /// audio files, which bae reads from the disk.
    pub fn feed_picture_read_share(
        &self,
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
    ) -> Arc<ShareStream> {
        share_stream(feed(
            self.runtime.clone(),
            self.run_feed(),
            move |library: &OpenLibrary, writer| {
                let library = library.clone();
                async move { follow_picture_read(library, source, slot, writer).await }
            },
        ))
    }
}

/// Write the share of the read of the picture of `source` in `slot` to
/// `writer` as it moves, until the library closes.
async fn follow_picture_read(
    library: OpenLibrary,
    source: BridgeCoverImageSource,
    slot: BridgePictureSlot,
    writer: StreamWriter<f64>,
) {
    let slot = slot.into_core();
    let manager = library.manager();
    let stored = match source {
        BridgeCoverImageSource::Library { image } => {
            manager.watch_library_image_read(&image, slot).await
        }
        BridgeCoverImageSource::ReleaseImage { release_id, source } => {
            manager.watch_gallery_read(&release_id, &source.into_core(), slot).await
        }
        #[cfg(desktop)]
        BridgeCoverImageSource::Remote { image } => {
            let image = image.into_core();
            return follow(library.import().watch_remote_image_read(&image, slot.pixels), writer)
                .await;
        }
        // bae reads these from the disk, and counts none of it.
        #[cfg(desktop)]
        BridgeCoverImageSource::Local { .. } | BridgeCoverImageSource::Embedded { .. } => return,
        #[cfg(not(desktop))]
        BridgeCoverImageSource::Remote { .. }
        | BridgeCoverImageSource::Local { .. }
        | BridgeCoverImageSource::Embedded { .. } => {
            let bug = "only a desktop shows catalog and import pictures";
            return writer.fail(BridgeError::internal(bug.to_string()), None);
        }
    };
    match stored {
        Ok(share) => follow(share, writer).await,
        // The read of the picture itself fails to the person; its ring only
        // turns.
        Err(error) => tracing::warn!("could not follow the read of a picture: {error}"),
    }
}

/// Write each value of `share` to `writer`, until the library closes.
async fn follow<K: Clone + Eq + std::hash::Hash>(
    mut share: ShareWatch<K>,
    writer: StreamWriter<f64>,
) {
    loop {
        match share.share() {
            Some(share) => writer.set_only(share),
            None => writer.remove_only(),
        }
        if share.changed().await.is_err() {
            return;
        }
    }
}
