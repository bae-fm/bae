//! What the screens show of the transfer queues: the releases that download
//! and those that are exported or saved.

use bae_records::TransferWait;
use bae_types::count_label::CountLabel;

/// What the library holds for a queued release, as the pane shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedRelease {
    /// The release's album title.
    pub title: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReleaseQueueProgress {
    pub queued: u32,
    pub active: u32,
    pub failed: u32,
}

/// What keeps a queue of releases from taking its next one, in words a person
/// reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueueWait {
    /// What holds uploads back too, in the same words.
    Transfer(TransferWait),
    /// The computer that keeps the library, with this name, gave coven's last
    /// pass no answer.
    Computer(String),
}

/// One count of a release transfer's summary line, and where the files it
/// counts stand: on the move, waiting their turn, or done. Core decides which
/// counts appear, in what order, and that a zero drops out
/// (`transfer_summary`); the UI words each and draws it by its stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferCount {
    pub label: CountLabel,
    pub stage: TransferStage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferStage {
    Moving,
    Waiting,
    Done,
}

/// A release transfer's summary from its counts, in order, each with its
/// catalog key and stage, each dropped when its count is zero.
pub fn transfer_summary<const N: usize>(
    counts: [(&str, u32, TransferStage); N],
) -> Vec<TransferCount> {
    counts
        .into_iter()
        .filter_map(|(key, count, stage)| {
            CountLabel::nonzero(key, count.into()).map(|label| TransferCount { label, stage })
        })
        .collect()
}

impl ReleaseQueueProgress {
    /// The Pinning screen's line for a queue of pins, of which `waiting` more
    /// wait for an original on the computer that keeps the library: the pins
    /// that run, failed, wait and are queued, each part dropped when its count
    /// is zero.
    pub fn pin_summary_parts(&self, waiting: u32) -> Vec<CountLabel> {
        [
            ("core.queue.pinning", self.active),
            ("core.queue.failed", self.failed),
            ("core.queue.waiting_to_pin", waiting),
            ("core.queue.queued_to_pin", self.queued),
        ]
        .into_iter()
        .filter_map(|(key, count)| CountLabel::nonzero(key, count.into()))
        .collect()
    }
}

#[cfg(test)]
#[path = "release_queue_tests.rs"]
mod tests;
