//! The transfer queues' reads on [`TransfersServices`]: the window a pane draws of
//! a queue, each entry with its release read from the queue's table with
//! it, so a title edited while the entry waits shows on its row; how many
//! entries are in each phase; and how far the active entry has got, which
//! travels apart, keyed by release.

use super::list_reads::{list_position, list_reads, list_rows, list_window};
use super::*;

impl TransfersServices {
    /// The reads of the download queue, in the order queued.
    pub fn download_list(&self) -> crate::lists::ListReads {
        list_reads(
            self,
            |services, window| services.subscribe_download_window(window),
            |services, key| services.subscribe_download_position(key),
            |services, position| async move {
                crate::reads::download_queue::download_key_at(services.library.store(), position)
                    .await
            },
        )
    }

    /// One window of the download queue as the Downloads pane draws it: the
    /// entries from one on in the order the person queued them, each joined
    /// with its release. Coven reruns the window's query when a write adds,
    /// removes, starts or fails an entry at or before its last row, or
    /// changes a release it shows.
    pub fn subscribe_download_window(
        &self,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::download_queue::subscribe_download_window(self.library.store(), window),
            |read| {
                crate::lists::ListWindowValue::of(read, |rows| crate::lists::ListRows::Downloads {
                    rows,
                })
            },
        )
    }

    /// How many entries the download queue holds.
    pub fn subscribe_download_count(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgeTransfersListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::download_queue::subscribe_download_row_count(self.library.store()),
        )
    }

    /// How many downloads come before the row at `key`.
    pub fn subscribe_download_position(
        &self,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::download_queue::subscribe_download_position(self.library.store(), key),
        )
    }

    /// How many downloads are in each phase, and whether the queue is paused:
    /// what the Downloads pane's controls show, the first value at once, then
    /// one after each write that changes them.
    pub fn subscribe_download_counts(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeDownloadCounts> {
        self.library.manager().values_until_closed(
            crate::reads::download_queue::subscribe_download_counts(self.library.store()),
        )
    }

    /// How far each downloading release has come (a pin's bytes, or a
    /// move-to-this-device's), sent as they move.
    pub fn watch_download_transfers(
        &self,
    ) -> bae_transfers::ReleaseTransfersWatch<bae_transfers::DownloadTransfer> {
        self.library.transfers().watch_download_transfers()
    }

    /// Read the export queue now: each entry with its release, and the active
    /// entry with the percent it has reached. The automation surface shows it
    /// as the export status.
    #[cfg(desktop)]
    pub async fn output_snapshot(
        &self,
    ) -> Result<bae_transfers::OutputSnapshot, bae_transfers::TransferError> {
        self.library.transfers().output_snapshot().await
    }

    /// The percent each exporting release has reached, sent as it moves.
    #[cfg(desktop)]
    pub fn watch_output_transfers(&self) -> bae_transfers::ReleaseTransfersWatch<u8> {
        self.library.transfers().watch_output_transfers()
    }
}
