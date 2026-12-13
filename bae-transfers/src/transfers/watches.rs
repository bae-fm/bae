//! The fast values of file transfers, which a watch tells as each one moves:
//! how far each file being sent or downloaded has got, and how far and how
//! fast each release with files being sent goes.

use super::*;

impl Transfers {
    /// How far and how fast each release with files being sent goes, and
    /// the files being sent together, told as each one moves.
    pub fn watch_outbox_transfers(&self) -> crate::OutboxTransfersWatch {
        crate::OutboxTransfersWatch::of(
            bae_store::live_results::LiveResults::new(
                self.records.subscribe_sending_uploads(),
                self.diagnostics.bug_sink(),
                self.store.undelivered_changes(),
            ),
            self.store.subscribe_upload_transfers(),
            self.clock.clone(),
            self.diagnostics.clone(),
        )
    }

    /// How far each file being sent has got, by file, told as each one
    /// moves.
    pub fn watch_upload_file_transfers(&self) -> crate::FileTransfersWatch {
        crate::FileTransfersWatch::of(self.store.subscribe_upload_transfers())
    }

    /// How far each file being downloaded to keep whole has got, by file,
    /// told as each one moves.
    pub fn watch_pin_file_transfers(&self) -> crate::FileTransfersWatch {
        crate::FileTransfersWatch::of(self.store.subscribe_download_file_transfers())
    }
}
