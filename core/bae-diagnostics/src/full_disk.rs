//! A full disk that core finds: no bug of bae's, and something the person can
//! act on, so who holds the library hears of it.

use std::sync::Arc;

use crate::Diagnostics;

/// Hears of each failure that a full disk caused, as [`Diagnostics`] is handed
/// it.
pub trait FullDiskListener: Send + Sync {
    /// A full disk stopped something. `detail` is what failed, causes and all.
    fn full_disk(&self, detail: &str);
}

impl Diagnostics {
    /// This sink, telling `listener` of each full disk as well as the log.
    pub fn telling_full_disks_to(self, listener: Arc<dyn FullDiskListener>) -> Self {
        Self { full_disks: Some(listener), ..self }
    }
}

#[cfg(test)]
#[path = "full_disk_tests.rs"]
mod tests;
