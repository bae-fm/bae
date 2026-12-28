//! The full disk that stopped a write nobody waited for, as `full_disk` keeps
//! it for the open library: [`FullDiskWriter`] puts the first one, and a read
//! composes [`FullDiskCauses`].

use std::sync::atomic::{AtomicBool, Ordering};

use bae_diagnostics::{Diagnostics, FullDiskListener, OwnedTasks, UiError, UiErrorCategory};
use bae_store::{DbError, Store};
use rusqlite::types::Value;
use tokio_util::sync::CancellationToken;

use crate::sync_status::fragments::CurrentSyncStatus;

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
    /// The full disk as the Activity panel lists it beside `sync`'s status,
    /// with its causes; `None` while sync's own failure is a full disk, which
    /// says the same.
    pub fn listed_beside(self, sync: CurrentSyncStatus) -> Result<Option<UiError>, DbError> {
        let sync_says_so = sync.into_snapshot()?.failure().is_some_and(|failure| {
            let UiError::Diagnostic { category, .. } = failure;
            category == UiErrorCategory::DiskFull
        });
        Ok((!sync_says_so)
            .then(|| UiError::diagnostic(UiErrorCategory::DiskFull, self.full_disk_detail)))
    }
}

/// Puts the open library's `full_disk` row as the first full disk is heard of,
/// and does nothing for the later ones, so a write that fails at each try
/// tells the person once.
pub struct FullDiskWriter {
    store: Store,
    /// The sink the write of the row runs under, and hears of its failure. It
    /// tells no listener of full disks, so that failure never comes back to
    /// this writer.
    diagnostics: Diagnostics,
    /// The write of the row, which [`Self::close`] waits for.
    writes: OwnedTasks,
    heard: AtomicBool,
}

impl FullDiskWriter {
    pub fn new(store: Store, diagnostics: Diagnostics, runtime: tokio::runtime::Handle) -> Self {
        let writes = OwnedTasks::new(diagnostics.clone(), runtime, CancellationToken::new());
        Self { store, diagnostics, writes, heard: AtomicBool::new(false) }
    }

    /// Wait for the write of the row, and start none after. The library's close
    /// calls this before it closes the store.
    pub async fn close(&self) {
        self.writes.close().await;
    }
}

impl FullDiskListener for FullDiskWriter {
    /// Start putting the row with `detail`, unless a full disk was heard of
    /// before. The put is a change on its way to the screens until it ends.
    fn full_disk(&self, detail: &str) {
        if self.heard.swap(true, Ordering::Relaxed) {
            return;
        }
        let store = self.store.clone();
        let undelivered = store.undelivered_changes().start();
        let row = vec![SINGLETON, detail.to_owned().into()];
        let diagnostics = self.diagnostics.clone();
        let put = async move {
            let put = store
                .change_host_tables(move |rows| {
                    rows.put(TABLE, row);
                })
                .await;
            if let Err(error) = put {
                diagnostics.report_failure("record the full disk", &error);
            }
            drop(undelivered);
        };
        if let Err(closed) = self.writes.spawn_to_end("record the full disk", put, |_| {}) {
            tracing::debug!("{closed}");
        }
    }
}

#[cfg(test)]
#[path = "full_disk_tests.rs"]
mod tests;
