//! The releases that this device downloads: pins, and moves back to this
//! device. Each is a download of coven's, named by the release's id: coven
//! keeps the queue and its pause, downloads one release at a time while sync
//! runs, and waits, tries again and ends each. bae asks, and hears each end.

use super::*;
use crate::download_asks::{DownloadRefusal, DownloadsAsked};
use bae_diagnostics::LocalId;

impl Transfers {
    /// Ask coven to pin releases for offline, in one write. The write skips a
    /// release that coven is pinning or that this device pins whole, and asks
    /// again for one whose download failed or waits, in its place. It passes
    /// over a release that the library no longer has and one with no files, and
    /// asks for the rest; `enqueue_pins` then returns an error for the first such
    /// release. A release whose files are not in the cloud is asked for too, and
    /// its pin fails as it runs.
    /// The computer that keeps the library has every release whole, so there
    /// the call fails and asks for nothing. Has coven try the computer that
    /// keeps the library at once where it doesn't answer, since the person
    /// wants what it has.
    pub async fn enqueue_pins(&self, release_ids: Vec<String>) -> Result<(), TransferError> {
        self.refuse_where_a_computer_keeps(ReleaseStorageAction::Pin).await?;
        let done = self
            .store
            .call(move |sql| crate::download_asks::ask_pins_on(sql, &release_ids))
            .await
            .map_err(|error| {
                self.diagnostics.report_failure("queue releases to pin", &error);
                TransferError::from(error)
            })?;
        if !done.asked.is_empty() {
            self.store.computer_needed();
        }
        first_refusal("pin", done).map_or(Ok(()), Err)
    }

    /// Ask coven to move the releases of a selection that still offer Move to
    /// This Device into `folder`, a folder the person picked, each in a folder
    /// of its own below it named for the release, in one write, and return the
    /// releases it asked for. coven downloads each release's files there and
    /// then switches them to this device only in one write, each copy becoming
    /// the original it records. A failure or a cancel before that write removes
    /// every copy and folder coven made, and the release stays in the cloud. A
    /// release with no folder name of its own, or with no files, is passed over,
    /// and the call returns an error for the first such release once the rest are
    /// asked for. A move that the person may not make fails as it runs. In a
    /// library that a
    /// computer keeps the call fails and asks for nothing: the move would take
    /// the release from every other device, and this one can't tell the
    /// person's own files on that computer from ones that a computer sent
    /// there.
    #[cfg(desktop)]
    pub async fn move_releases_to_this_device(
        &self,
        release_ids: Vec<String>,
        folder: &std::path::Path,
    ) -> Result<Vec<String>, TransferError> {
        self.refuse_where_a_computer_keeps(ReleaseStorageAction::MoveToThisDevice).await?;
        let (selection, folder) = (release_ids.clone(), folder.to_path_buf());
        let done = self
            .store
            .call(move |sql| crate::download_asks::ask_moves_on(sql, &selection, &folder))
            .await
            .map_err(|error| {
                self.diagnostics.report_failure("queue releases to move to this device", &error);
                TransferError::from(error)
            })?;
        let decided = |id: &String| {
            done.asked.contains(id) || done.refused.iter().any(|(refused, _)| refused == id)
        };
        for release_id in release_ids.iter().filter(|id| !decided(id)) {
            tracing::info!(%release_id, "release no longer offers a move to this device");
        }
        let asked = done.asked.clone();
        first_refusal("move to this device", done).map_or(Ok(asked), Err)
    }

    /// Pause the library's downloads, or resume them. Pausing stops the
    /// running download at once, and resuming goes on from the bytes it has.
    /// coven keeps the setting.
    pub async fn set_downloads_paused(&self, paused: bool) -> Result<(), TransferError> {
        Ok(self.store.call(move |sql| Ok(sql.set_downloads_paused(paused)?)).await?)
    }

    /// Cancel a release's download, in any state: coven removes the bytes it
    /// downloaded, pins nothing and makes nothing local. A release with no
    /// download stays as it is.
    pub async fn cancel_download(&self, release_id: &str) -> Result<(), TransferError> {
        let cancelled = release_id.to_string();
        self.store.call(move |sql| Ok(sql.cancel_download(&cancelled)?)).await?;
        Ok(())
    }

    /// Try each download that failed again.
    pub async fn retry_downloads(&self) -> Result<(), TransferError> {
        Ok(self.store.call(|sql| Ok(sql.retry_failed_downloads()?)).await?)
    }

    /// Try one release's download again now, when it failed or waits; the other
    /// downloads stay as they are.
    pub async fn retry_download(&self, release_id: &str) -> Result<(), TransferError> {
        let retried = release_id.to_string();
        self.store.call(move |sql| Ok(sql.retry_download(&retried)?)).await?;
        Ok(())
    }

    /// Record each download that finishes or fails, as coven tells it, until
    /// the store closes.
    pub(super) async fn record_download_ends(self, mut ends: coven::DownloadEnds) {
        while let Some(ended) = ends.next().await {
            let coven::DownloadEnd { name: release_id, kind, files, end } = ended;
            let action = match kind {
                coven::DownloadKind::Pin => ReleaseStorageAction::Pin,
                coven::DownloadKind::Move => ReleaseStorageAction::MoveToThisDevice,
            };
            self.record_telemetry(match end {
                coven::DownloadEnded::Finished => {
                    tracing::info!(%release_id, ?action, "release downloaded");
                    TelemetryEvent::StorageTransferCompleted {
                        action,
                        release_id: LocalId(release_id),
                        file_count: u32::try_from(files.len()).expect("a release's files fit a u32"),
                    }
                }
                coven::DownloadEnded::Failed(record) => {
                    tracing::error!(%release_id, ?action, failure = %record, "release download failed");
                    TelemetryEvent::StorageTransferFailed {
                        action,
                        release_id: LocalId(release_id),
                    }
                }
            });
        }
    }
}

/// The error for the releases that bae asked no download of. Logs each and
/// returns the first, a missing release before a refused one; `None` when coven
/// has each download that the person asked for.
fn first_refusal(download: &str, done: DownloadsAsked) -> Option<TransferError> {
    let missing = done.missing.into_iter().map(|release_id| {
        (release_id.clone(), TransferError::release_missing(&release_id, TransferWork::Transfer))
    });
    let refused = done.refused.into_iter().map(|(release_id, refusal): (_, DownloadRefusal)| {
        (release_id.clone(), TransferError::DownloadRefused { release_id, refusal })
    });
    let mut first = None;
    for (release_id, error) in missing.chain(refused) {
        tracing::error!(%release_id, download, failure = %error, "release download refused");
        first.get_or_insert(error);
    }
    first
}
