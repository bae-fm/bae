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
}
