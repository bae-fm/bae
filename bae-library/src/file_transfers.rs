//! How far each file in flight one way has got, for a surface that draws
//! each file on its own: coven's transfer watch, each file's progress as the
//! share of its encrypted object moved. Progress lives only in coven's
//! memory, so no table holds it and no live query reads it.

use std::collections::BTreeMap;

use bae_transfers::file_progress::fraction;

/// A change to one file's share moved, or every file's.
#[derive(Debug, Clone, PartialEq)]
pub enum FileTransferChange {
    /// Every file in flight, as a reader first hears them; a file not listed
    /// has nothing in flight.
    Reset(BTreeMap<coven::FileId, f64>),
    /// The file started, or its share moved.
    Updated { file: coven::FileId, fraction: f64 },
    /// The file's transfer ended, whether it finished or not.
    Removed { file: coven::FileId },
}

impl FileTransferChange {
    fn of(change: coven::TransferChange) -> Self {
        match change {
            coven::TransferChange::Reset(files) => Self::Reset(
                files.into_iter().map(|(file, progress)| (file, fraction(progress))).collect(),
            ),
            coven::TransferChange::Updated { file, progress } => {
                Self::Updated { file, fraction: fraction(progress) }
            }
            coven::TransferChange::Removed { file, .. } => Self::Removed { file },
        }
    }
}

/// Every file in flight one way, for a reader that draws each: all of them
/// first, then each file whose share moved, started or ended.
pub struct FileTransfersWatch {
    watch: coven::TransferWatch,
}

impl FileTransfersWatch {
    pub(crate) fn of(watch: coven::TransferWatch) -> Self {
        Self { watch }
    }

    /// Every file in flight as one `Reset` on the first read; after that,
    /// wait for a file's share to change and name each file it changed for.
    /// `None` once the store has closed.
    pub async fn next(&mut self) -> Option<Vec<FileTransferChange>> {
        Some(self.watch.next().await?.into_iter().map(FileTransferChange::of).collect())
    }
}
