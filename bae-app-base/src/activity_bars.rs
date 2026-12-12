//! Each Activity transfer line's bar, as the share of its batch's bytes done.
//! Each line has its own watch. A live query of the library's tables gives
//! the line's share done and each file or release that bae is transferring
//! for the line, with its share of the batch. The Uploading line's watch adds
//! coven's upload watch, which says how far each file being sent has got. A
//! download line's watch adds the progress of the releases downloading as its
//! kind, from the download queue. A watch computes its bar again from its
//! query's latest rows and its latest progress whenever either changes, and
//! a change to another line's batch or progress does not wake it. Each
//! watch passes on with its bar the part of the store's count of the rows it
//! computed the bar from, until the app has the bar (`Counted`).

use bae_store::live_results::{Counted, LiveResults};
use bae_store::DbError;
use bae_transfers::{DownloadKind, DownloadTransfer, ReleaseTransfersWatch};
use bae_views::BatchBar;
use std::collections::BTreeMap;

/// The Uploading line's bar: `rows`' share done plus, for each file bae is
/// sending, its share of the batch times the fraction of it that bae has
/// sent. A file whose progress `sent` does not hold adds nothing.
pub(crate) fn upload_bar(
    rows: &BatchBar<coven::FileId>,
    sent: &BTreeMap<coven::FileId, coven::TransferProgress>,
) -> f64 {
    bar(rows, |file| {
        sent.get(file).map(|progress| bae_transfers::file_progress::fraction(*progress))
    })
}

/// The fraction of its release that `transfer` has downloaded, if it is a
/// download of `kind`.
fn download_fraction(kind: DownloadKind, transfer: &DownloadTransfer) -> Option<f64> {
    match (kind, transfer) {
        (DownloadKind::Pin, DownloadTransfer::Pin(progress)) => Some(progress.fraction),
        (DownloadKind::MoveToThisDevice, DownloadTransfer::MoveToThisDevice(progress)) => {
            Some(progress.fraction)
        }
        (DownloadKind::Pin, DownloadTransfer::MoveToThisDevice(_))
        | (DownloadKind::MoveToThisDevice, DownloadTransfer::Pin(_)) => None,
    }
}

/// How far each release downloading as `kind` has got.
fn kind_fractions(
    kind: DownloadKind,
    downloading: &BTreeMap<String, DownloadTransfer>,
) -> BTreeMap<String, f64> {
    downloading
        .iter()
        .filter_map(|(release_id, transfer)| {
            Some((release_id.clone(), download_fraction(kind, transfer)?))
        })
        .collect()
}

/// A download line's bar: `rows`' share done plus, for each release
/// downloading, its share of the batch times how far `downloaded` says it has
/// got. A release `downloaded` does not hold adds nothing.
pub(crate) fn download_bar(rows: &BatchBar<String>, downloaded: &BTreeMap<String, f64>) -> f64 {
    bar(rows, |release_id| downloaded.get(release_id).copied())
}

/// `rows`' share done plus each moving key's share times the fraction
/// `fraction` gives it, or nothing when it gives none.
fn bar<Key>(rows: &BatchBar<Key>, fraction: impl Fn(&Key) -> Option<f64>) -> f64 {
    rows.done
        + rows
            .moving
            .iter()
            .map(|moving| moving.share * fraction(&moving.key).unwrap_or(0.0))
            .sum::<f64>()
}

/// The Uploading line's bar for a reader that draws it: once the query first
/// reads, then each time the query or an upload changes.
pub struct UploadBarWatch {
    rows: LiveResults<coven::LiveQuery<BatchBar<coven::FileId>, DbError>>,
    uploads: coven::TransferWatch,
    /// The rows as the query last read them; `None` until it first does.
    read: Option<BatchBar<coven::FileId>>,
    /// How far each file being sent has got, as the upload watch last told
    /// it.
    sent: BTreeMap<coven::FileId, coven::TransferProgress>,
}

impl UploadBarWatch {
    pub(crate) fn of(
        rows: LiveResults<coven::LiveQuery<BatchBar<coven::FileId>, DbError>>,
        uploads: coven::TransferWatch,
    ) -> Self {
        Self { rows, uploads, read: None, sent: BTreeMap::new() }
    }

    /// Waits until the query reads or an upload moves, once the query has
    /// read for the first time, and returns the bar, or the failure that kept
    /// the query from reading. Returns `None` once the query or the upload
    /// watch stops because its store closed.
    pub async fn next_counted(&mut self) -> Option<Counted<Result<f64, DbError>>> {
        loop {
            let mut count = None;
            tokio::select! {
                read = self.rows.next_counted() => {
                    let read = read?;
                    count = read.count;
                    match read.value {
                        #[expect(
                            clippy::read_kept_state,
                            reason = "keeps the bar rows' query's latest result, to add it to the upload watch's latest progress each time either changes; the latest value of each input, not a copy of what it sent"
                        )]
                        Ok(rows) => self.read = Some(rows),
                        Err(error) => return Some(Counted { value: Err(error), count }),
                    }
                }
                changes = self.uploads.next() => {
                    bae_transfers::file_progress::apply(&mut self.sent, changes?);
                }
            }
            if let Some(rows) = &self.read {
                return Some(Counted { value: Ok(upload_bar(rows, &self.sent)), count });
            }
        }
    }
}

/// The bar of one download line, Pinning or Moving to this device, for a
/// reader that draws it: once the query first reads, then each time the query
/// or the progress of a release downloading as the line's kind changes.
pub struct DownloadBarWatch {
    kind: DownloadKind,
    rows: LiveResults<coven::LiveQuery<BatchBar<String>, DbError>>,
    downloads: ReleaseTransfersWatch<DownloadTransfer>,
    /// The rows as the query last read them; `None` until it first does.
    read: Option<BatchBar<String>>,
    /// How far each release downloading as the line's kind has got, as the
    /// download queue last told it.
    downloaded: BTreeMap<String, f64>,
}

impl DownloadBarWatch {
    pub(crate) fn of(
        kind: DownloadKind,
        rows: LiveResults<coven::LiveQuery<BatchBar<String>, DbError>>,
        downloads: ReleaseTransfersWatch<DownloadTransfer>,
    ) -> Self {
        Self { kind, rows, downloads, read: None, downloaded: BTreeMap::new() }
    }

    /// Waits until the query reads or a release downloading as the line's
    /// kind moves, once the query has read for the first time, and returns
    /// the bar, or the failure that kept the query from reading. Progress
    /// of the other kind's releases changes nothing the bar uses, so it ends
    /// no wait. Returns `None` once the query or the download queue stops because its
    /// store closed.
    pub async fn next_counted(&mut self) -> Option<Counted<Result<f64, DbError>>> {
        loop {
            let mut count = None;
            tokio::select! {
                read = self.rows.next_counted() => {
                    let read = read?;
                    count = read.count;
                    match read.value {
                        #[expect(
                            clippy::read_kept_state,
                            reason = "keeps the bar rows' query's latest result, to add it to the download queue's latest progress of its kind each time either changes; the latest value of each input, not a copy of what it sent"
                        )]
                        Ok(rows) => self.read = Some(rows),
                        Err(error) => return Some(Counted { value: Err(error), count }),
                    }
                }
                downloading = self.downloads.next() => {
                    let downloaded = kind_fractions(self.kind, &downloading?);
                    if downloaded == self.downloaded {
                        continue;
                    }
                    #[expect(
                        clippy::read_kept_state,
                        reason = "keeps the download queue's latest progress of the line's kind, to add it to the bar rows' query's latest result each time either changes; the latest value of each input, not a copy of what it sent"
                    )]
                    {
                        self.downloaded = downloaded;
                    }
                }
            }
            if let Some(rows) = &self.read {
                return Some(Counted { value: Ok(download_bar(rows, &self.downloaded)), count });
            }
        }
    }
}

/// An Activity transfer line that has a bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityLine {
    Uploads,
    Pins,
    MovingToThisDevice,
}

/// One line's bar, as its own watch last told it: the share of its batch's
/// bytes done, from 0 to 1, or the failure that kept its query from reading.
#[derive(Debug)]
pub struct ActivityBarChange {
    pub line: ActivityLine,
    pub bar: Result<f64, DbError>,
}

/// Every Activity transfer line's bar for a reader that draws them: each
/// line's own watch tells its bar when that line's rows or progress change,
/// and no other line's change wakes it.
pub struct ActivityBarsWatch {
    uploads: UploadBarWatch,
    pins: DownloadBarWatch,
    moves: DownloadBarWatch,
}

impl ActivityBarsWatch {
    pub(crate) fn of(
        uploads: UploadBarWatch,
        pins: DownloadBarWatch,
        moves: DownloadBarWatch,
    ) -> Self {
        Self { uploads, pins, moves }
    }

    /// Waits until a line's watch tells its bar, and returns the line with
    /// it. Returns `None` once a line's watch stops because its store closed.
    pub async fn next_counted(&mut self) -> Option<Counted<ActivityBarChange>> {
        let (line, bar) = tokio::select! {
            bar = self.uploads.next_counted() => (ActivityLine::Uploads, bar?),
            bar = self.pins.next_counted() => (ActivityLine::Pins, bar?),
            bar = self.moves.next_counted() => (ActivityLine::MovingToThisDevice, bar?),
        };
        Some(Counted { value: ActivityBarChange { line, bar: bar.value }, count: bar.count })
    }
}

#[cfg(test)]
#[path = "activity_bars_tests.rs"]
mod tests;
