//! Settling the playback queue as the library opens, for [`LibraryManager`].

use super::*;

impl LibraryManager {
    /// Settle the playback queue for starting playback: kept when it will be
    /// resumed (`resume`, and a resume row stored), emptied with the resume
    /// row otherwise.
    pub async fn settle_playback_queue(&self, resume: bool) -> Result<(), LibraryError> {
        Ok(bae_playback::tables::settle_playback_queue(&self.store, resume).await?)
    }
}

#[cfg(test)]
#[path = "playback_state_tests.rs"]
mod tests;
