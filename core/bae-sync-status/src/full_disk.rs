//! The full disk that stopped a write nobody waited for, as `full_disk` keeps
//! it for the open library: [`FullDiskWriter`] puts the first one, and a read
//! composes [`FullDiskCauses`].

use std::sync::atomic::{AtomicBool, Ordering};

use bae_diagnostics::{Diagnostics, FullDiskListener, ReportedTask, UiError, UiErrorCategory};
use bae_store::Store;
use rusqlite::types::Value;

/// The host table that holds the full disk, and its one row's key.
const TABLE: &str = "full_disk";
const SINGLETON: Value = Value::Integer(1);

coven::fragment!(
    FullDiskCauses,
    r#"
    SELECT stopped.detail AS full_disk_detail
    FROM full_disk AS stopped
"#
);

impl FullDiskCauses {
    /// The full disk as the person is told of it, with its causes.
    pub fn into_error(self) -> UiError {
        UiError::diagnostic(UiErrorCategory::DiskFull, self.full_disk_detail)
    }
}

/// Puts the open library's `full_disk` row as the first full disk is heard of,
/// and does nothing for the later ones, so a write that fails at each try
/// tells the person once.
pub struct FullDiskWriter {
    store: Store,
    /// The sink the write of the row runs under. It tells no listener of full
    /// disks.
    diagnostics: Diagnostics,
    runtime: tokio::runtime::Handle,
    heard: AtomicBool,
}

impl FullDiskWriter {
    pub fn new(store: Store, diagnostics: Diagnostics, runtime: tokio::runtime::Handle) -> Self {
        Self { store, diagnostics, runtime, heard: AtomicBool::new(false) }
    }

    /// Start putting the row with `detail`, unless a full disk was heard of
    /// before. The put is a change on its way to the screens until it ends.
    fn record(&self, detail: &str) -> Option<ReportedTask> {
        if self.heard.swap(true, Ordering::Relaxed) {
            return None;
        }
        let store = self.store.clone();
        let undelivered = store.undelivered_changes().start();
        let row = vec![SINGLETON, detail.to_owned().into()];
        let put = async move {
            let put = store
                .change_host_tables(move |rows| {
                    rows.put(TABLE, row);
                })
                .await;
            // Not `report_failure`, which would tell this writer of a full disk
            // again.
            if let Err(error) = put {
                tracing::error!("record the full disk: {error}");
            }
            drop(undelivered);
        };
        Some(self.diagnostics.spawn_reported(&self.runtime, "record the full disk", put, |_| {}))
    }
}

impl FullDiskListener for FullDiskWriter {
    fn full_disk(&self, detail: &str) {
        // Nobody waits for the write of the row.
        drop(self.record(detail));
    }
}

#[cfg(test)]
#[path = "full_disk_tests.rs"]
mod tests;
