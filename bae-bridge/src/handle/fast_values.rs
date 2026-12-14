//! `AppHandle`'s `feed_*` calls: each hands back a stream of values core
//! sends many times a second, built in [`crate::screens`], and runs the feed
//! that writes it as the library's work, until the host cancels or drops the
//! stream or the library closes. These are the only calls that carry such
//! values to a host.

use std::sync::Arc;

use super::*;
use crate::screens::FastValueStream;

impl AppHandle {
    /// Where a stream's feed runs: as the library's work, until the stream
    /// is cancelled or dropped or the library closes.
    fn run_feed(
        &self,
    ) -> impl FnOnce(
        bae_app_base::CancellationToken,
        bae_bridge_shared::fast_value_stream::Writes<AppServices>,
    ) + '_ {
        |stop, writes| self.deliver_until(stop, writes)
    }
}

#[uniffi::export]
impl AppHandle {
    /// Write the share of each Activity transfer line's batch bytes done
    /// into a stream by line, under the key `BridgeActivityLine` gives it.
    /// A failed read empties the stream, and the app's next pull gets the
    /// error; the next bars fill the stream again.
    pub fn feed_activity_bars(&self) -> Arc<FastValueStream> {
        crate::screens::activity_bars(self.runtime.clone(), self.run_feed())
    }
}

#[uniffi::export]
impl AppHandle {
    /// Write the parts of the playing track whose bytes this device holds
    /// into a stream keyed by track id, the playing track's alone.
    pub fn feed_track_buffered(&self) -> Arc<FastValueStream> {
        crate::screens::track_buffered(self.runtime.clone(), self.run_feed())
    }
}

#[cfg(desktop)]
#[uniffi::export]
impl AppHandle {
    /// Write how far through its step each running import is into a stream
    /// by candidate key.
    pub fn feed_import_percents(&self) -> Arc<FastValueStream> {
        crate::screens::import_percents(self.runtime.clone(), self.run_feed())
    }
}
