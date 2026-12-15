//! How far each file in flight one way has got: coven's transfer watch
//! tells each file's progress as the share of its encrypted object moved.

use std::collections::BTreeMap;

/// The share of a file's object moved so far, from 0 to 1. An object coven
/// reports no size for has moved none of it.
pub fn fraction(progress: coven::TransferProgress) -> f64 {
    bae_types::progress::share_done(progress.bytes_transferred, progress.bytes_total)
}

/// Apply what a transfer watch told to `held`, the progress of each file in
/// flight as the reader last heard it.
pub fn apply(
    held: &mut BTreeMap<coven::FileId, coven::TransferProgress>,
    changes: Vec<coven::TransferChange>,
) {
    for change in changes {
        match change {
            coven::TransferChange::Reset(files) => *held = files,
            coven::TransferChange::Updated { file, progress } => {
                held.insert(file, progress);
            }
            coven::TransferChange::Removed { file, .. } => {
                held.remove(&file);
            }
        }
    }
}

#[cfg(test)]
#[path = "file_progress_tests.rs"]
mod tests;
