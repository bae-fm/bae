//! Whole reads of the library's stored files, each with how far it has got
//! while it fetches from storage, for the lightbox's ring.

use super::*;
use bae_util::running_shares::ShareWatch;

impl Records {
    /// The share of the whole read of `file` now running, as it moves; none
    /// while no read of it fetches from storage, as while this device has its
    /// bytes already. The furthest of the reads running at once.
    pub fn watch_file_read(&self, file: coven::FileId) -> ShareWatch<coven::FileId> {
        self.reads.watch_key(file)
    }

    /// The whole of the stored file `file`, read in one place of `lease`.
    pub(super) async fn read_whole_file(
        &self,
        file: &coven::FileRef,
        lease: &coven::FileLease,
    ) -> Result<Vec<u8>, coven::FileReadError> {
        let stream = self.store.open_file_stream(file, lease).await?;
        let size = stream.plaintext_size();
        let share = self.reads.run(file.id());
        // coven tells the bytes of the range here only for a range that has
        // some, so the size it divides by is above zero.
        let progress =
            coven::ReadProgress::new(move |here| share.reached(here as f64 / size as f64));
        stream.read_at_reporting(0, size, &progress).await
    }
}
