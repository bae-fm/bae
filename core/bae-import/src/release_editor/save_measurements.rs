//! How far each release save that measures audio has got, by release id, for
//! the editor's ring. A save's share is in the counts while the save runs.

use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::watch;

type Shares = HashMap<String, f64>;

/// Keeps the share of its audio each running release save has measured.
#[derive(Clone)]
pub(crate) struct SaveMeasurements {
    shares: Arc<watch::Sender<Shares>>,
}

impl SaveMeasurements {
    pub(crate) fn new() -> Self {
        Self { shares: Arc::new(watch::Sender::new(Shares::new())) }
    }

    /// The measurement of a save of `release_id`, whose share goes once the
    /// measurement is dropped.
    pub(crate) fn measure(&self, release_id: &str) -> SaveMeasurement {
        SaveMeasurement { release_id: release_id.to_string(), shares: self.shares.clone() }
    }

    pub(crate) fn watch(&self) -> SaveMeasurementsWatch {
        SaveMeasurementsWatch(self.shares.subscribe())
    }
}

/// One save's measurement.
pub(crate) struct SaveMeasurement {
    release_id: String,
    shares: Arc<watch::Sender<Shares>>,
}

impl SaveMeasurement {
    /// The save has measured `share` of its audio, from 0 to 1.
    pub(crate) fn measured(&self, share: f64) {
        self.shares.send_modify(|shares| {
            shares.insert(self.release_id.clone(), share);
        });
    }
}

impl Drop for SaveMeasurement {
    fn drop(&mut self) {
        self.shares.send_if_modified(|shares| shares.remove(&self.release_id).is_some());
    }
}

/// The shares, now and as they move, from the editor that made it.
pub struct SaveMeasurementsWatch(watch::Receiver<Shares>);

impl SaveMeasurementsWatch {
    /// The share of each save that measures, by release id; the value seen
    /// from here on.
    pub fn shares(&mut self) -> HashMap<String, f64> {
        self.0.borrow_and_update().clone()
    }

    /// Wait until the shares move; an error once the editor is gone.
    pub async fn changed(&mut self) -> Result<(), watch::error::RecvError> {
        self.0.changed().await
    }
}

#[cfg(test)]
#[path = "save_measurements_tests.rs"]
mod tests;
