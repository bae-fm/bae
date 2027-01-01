//! The notice bae shows after a copy behind another installation of its
//! device resets at once.

use super::{CopyBehind, StoredAt};
use bae_types::count_label::CountLabel;

/// The notice bae shows after a library finds its device id in use and
/// resets right away: a sentence that says where the library was loaded from,
/// then one sentence for each kind of unsent work the reset discarded, in that
/// order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyResetNotice {
    pub from: StoredAt,
    /// The discarded edits, then the discarded files; a kind with a count
    /// of zero has no sentence.
    pub counts: Vec<CountLabel>,
}

impl CopyResetNotice {
    /// The notice for the reset of the copy `behind`, or `None` when the
    /// copy had no unsent work: bae then shows no notice.
    pub fn of(behind: CopyBehind) -> Option<Self> {
        let CopyBehind { from, unsent } = behind;
        let counts: Vec<CountLabel> = [
            CountLabel::nonzero("core.sync.copy_reset.edits", unsent.writes),
            CountLabel::nonzero("core.sync.copy_reset.files", unsent.files),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!counts.is_empty()).then_some(Self { from, counts })
    }
}

#[cfg(test)]
#[path = "copy_reset_notice_tests.rs"]
mod tests;
