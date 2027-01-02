//! How far the running download has come: one count of a release's bytes, for
//! a pin and for a move to this device alike, from coven's watch of its file
//! transfers and a live query of the files that are whole.

use std::collections::BTreeMap;

use super::*;
use crate::download_snapshot::MoveToThisDeviceFileProgress;
use crate::{
    DownloadRate, DownloadTransfer, DownloadTransferProgress, MoveToThisDeviceTransferProgress,
};
use coven::DownloadKind;

// Each file of the release that coven downloads now, with its plaintext size
// and whether this device has it whole: for a pin, pinned already or down and
// waiting for the write that pins the release's files together, and for a move,
// placed in the person's folder.
coven::read!(
    RunningDownloadFiles { kind: DownloadKind, file: coven::FileId, size: u64, whole: bool },
    r#"
    SELECT running.id AS download, running.name AS release_id, running.kind,
           file.stored_file AS file, stored.size,
           CASE running.kind
                WHEN 'pin' THEN EXISTS (SELECT 1 FROM coven_pins AS pin
                                        WHERE pin.file = file.stored_file)
                                OR EXISTS (SELECT 1 FROM coven_pin_downloaded AS down
                                           WHERE down.file = file.stored_file)
                ELSE EXISTS (SELECT 1 FROM coven_device_only_placed AS placed
                             WHERE placed.file = file.stored_file)
           END AS whole
    FROM coven_running_download AS active
    JOIN coven_downloads AS running ON running.name = active.name
    JOIN @bae_records::records::spread_fragments::ReleaseFileRow AS file
      ON file.release_id = running.name
    JOIN coven_files AS stored ON stored.id = file.stored_file
"#
);

/// How far each file in flight has got.
type Moving = BTreeMap<coven::FileId, coven::TransferProgress>;

/// The download that runs, as the store reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RunningDownload {
    /// coven's id of the download. One that the person cancelled and asked for
    /// again has another.
    download: i64,
    release_id: String,
    kind: DownloadKind,
    /// Each file's plaintext size, and whether it is whole.
    files: BTreeMap<coven::FileId, (u64, bool)>,
}

impl RunningDownload {
    /// The download that `rows` are the files of; `None` while none runs, and
    /// for a release that the library no longer has, whose files it can't name.
    fn of(rows: Vec<RunningDownloadFilesRow>) -> Option<Self> {
        let first = rows.first()?;
        let (download, release_id, kind) = (first.download, first.release_id.clone(), first.kind);
        let files = rows.into_iter().map(|row| (row.file, (row.size, row.whole))).collect();
        Some(Self { download, release_id, kind, files })
    }

    /// The bytes that this device has of `file`, as far as `moving` says its
    /// transfer has got: its whole size once it is whole, and until then the
    /// share of its size that its object has moved.
    fn held_of(&self, file: &coven::FileId, moving: &Moving) -> u64 {
        match self.files.get(file) {
            None => 0,
            Some((size, true)) => *size,
            Some((size, false)) => moving.get(file).map_or(0, |moved| share(*size, *moved)),
        }
    }

    /// The bytes of its files that `change` tells were moved since `moving`.
    /// The first that the watch tells of a transfer is where it starts, which
    /// an earlier run may have brought it to, so that moves none.
    fn moved_by(&self, change: &coven::TransferChange, moving: &Moving) -> u64 {
        let (file, now) = match change {
            coven::TransferChange::Updated { file, progress } => (file, Some(*progress)),
            coven::TransferChange::Removed { file, end: coven::TransferEnd::Finished } => {
                (file, None)
            }
            coven::TransferChange::Removed { .. } | coven::TransferChange::Reset(_) => return 0,
        };
        let (Some((size, _)), Some(before)) = (self.files.get(file), moving.get(file)) else {
            return 0;
        };
        now.map_or(*size, |now| share(*size, now)).saturating_sub(share(*size, *before))
    }

    /// How far the release has come, at `rate` at `now`.
    fn transfer(
        &self,
        moving: &Moving,
        rate: &DownloadRate,
        now: std::time::Duration,
    ) -> DownloadTransfer {
        let held = self.files.keys().map(|file| self.held_of(file, moving)).sum();
        let total = self.files.values().map(|(size, _)| size).sum();
        let progress = DownloadTransferProgress::new(held, total);
        match self.kind {
            DownloadKind::Pin => DownloadTransfer::Pin(rate.measure(progress, now)),
            DownloadKind::Move => {
                // A move downloads one file at a time.
                let file = self.files.iter().find_map(|(file, (size, whole))| {
                    let progress = moving.get(file).filter(|_| !whole)?;
                    Some(MoveToThisDeviceFileProgress {
                        file: *file,
                        bytes_done: share(*size, *progress),
                        bytes_total: *size,
                    })
                });
                DownloadTransfer::MoveToThisDevice(MoveToThisDeviceTransferProgress {
                    file,
                    bytes_done: progress.bytes_done,
                    bytes_total: progress.bytes_total,
                    fraction: progress.fraction,
                })
            }
        }
    }
}

/// The share of a file's `size` that its object has moved.
fn share(size: u64, progress: coven::TransferProgress) -> u64 {
    (size as f64 * crate::file_progress::fraction(progress)) as u64
}

/// What the watch and the live query last told of the downloads.
#[derive(Default)]
struct DownloadProgress {
    moving: Moving,
    /// The download that runs, and how fast it goes.
    running: Option<(RunningDownload, DownloadRate)>,
}

impl DownloadProgress {
    /// Take what the watch told.
    fn heard(&mut self, changes: Vec<coven::TransferChange>) {
        for change in changes {
            if let Some((running, rate)) = &mut self.running {
                rate.moved(running.moved_by(&change, &self.moving));
            }
            crate::file_progress::apply(&mut self.moving, vec![change]);
        }
    }

    /// Take a read of the download that runs, at `now`.
    fn read(&mut self, running: Option<RunningDownload>, now: std::time::Duration) {
        self.running = running.map(|running| match self.running.take() {
            Some((was, rate)) if was.download == running.download => (running, rate),
            _ => (running, DownloadRate::begin(now)),
        });
    }

    /// The release that downloads and how far it has come at `now`; `None`
    /// while none does.
    fn transfer(&self, now: std::time::Duration) -> Option<(String, DownloadTransfer)> {
        let (running, rate) = self.running.as_ref()?;
        Some((running.release_id.clone(), running.transfer(&self.moving, rate, now)))
    }
}

impl Transfers {
    /// Follow the download that runs and list how far it has come, until the
    /// store closes.
    pub(super) async fn follow_running_download(self) {
        let running = self
            .store
            .subscribe(RunningDownloadFilesParams {})
            .process(|rows| Ok(RunningDownload::of(rows)));
        let mut running = self.store.results(running);
        let mut transfers = self.store.subscribe_download_file_transfers();
        let mut progress = DownloadProgress::default();
        loop {
            tokio::select! {
                read = running.next() => match read {
                    Some(Ok(read)) => progress.read(read, self.clock.elapsed()),
                    Some(Err(error)) => {
                        self.diagnostics.report_failure("read the running download", &error);
                        progress.read(None, self.clock.elapsed());
                    }
                    None => break,
                },
                changes = transfers.next() => match changes {
                    Some(changes) => progress.heard(changes),
                    None => break,
                },
            }
            self.download_transfers.replace(progress.transfer(self.clock.elapsed()));
        }
        self.download_transfers.replace(None);
    }
}

#[cfg(test)]
#[path = "download_progress_tests.rs"]
mod tests;
