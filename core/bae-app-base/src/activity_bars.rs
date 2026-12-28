//! Each Activity line's bar, as the share of its work done. Each line has its
//! own watch. A live query of the library's tables gives a transfer line's
//! share done and each file or release that bae is transferring for the line,
//! with its share of the batch. The Uploading line's watch adds coven's upload
//! watch, which says how far each file being sent has got. A download line's
//! watch adds the progress of the releases downloading as its kind, from the
//! download queue. The Syncing changes line's watch counts the picture batch
//! as the Uploading line's counts its batch while bae sends a picture, and
//! otherwise what coven's pass progress says, which can be nothing. A watch
//! computes its bar again from its query's latest rows and its latest
//! progress whenever either changes, and a change to another line's batch
//! wakes no transfer line's watch. A failed read leaves a watch no rows, so it
//! tells no bar until its query reads again. Each watch passes on with its bar
//! the part of the store's count of the rows it computed the bar from, until
//! the app has the bar (`Counted`).

use bae_store::live_results::{Counted, LatestRows, LiveResults};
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
    rows: LatestRows<BatchBar<coven::FileId>>,
    uploads: coven::TransferWatch,
    /// How far each file being sent has got, as the upload watch last told
    /// it.
    sent: BTreeMap<coven::FileId, coven::TransferProgress>,
}

impl UploadBarWatch {
    pub(crate) fn of(
        rows: LiveResults<coven::LiveQuery<BatchBar<coven::FileId>, DbError>>,
        uploads: coven::TransferWatch,
    ) -> Self {
        Self { rows: LatestRows::new(rows), uploads, sent: BTreeMap::new() }
    }

    /// Waits until the query reads, or an upload moves while the query's
    /// latest result has rows, and returns the bar, or the failure that kept
    /// the query from reading. Returns `None` once the query or the upload
    /// watch stops because its store closed.
    pub async fn next_counted(&mut self) -> Option<Counted<Result<f64, DbError>>> {
        loop {
            let mut count = None;
            tokio::select! {
                read = self.rows.next_counted() => {
                    let (read, part) = read?.into_parts();
                    count = part;
                    if let Err(error) = read {
                        return Some(Counted::new(Err(error), count));
                    }
                }
                changes = self.uploads.next() => {
                    bae_transfers::file_progress::apply(&mut self.sent, changes?);
                }
            }
            if let Some(rows) = self.rows.rows() {
                return Some(Counted::new(Ok(upload_bar(rows, &self.sent)), count));
            }
        }
    }
}

/// The bar of one download line, Pinning or Moving to this device, for a
/// reader that draws it: once the query first reads, then each time the query
/// or the progress of a release downloading as the line's kind changes.
pub struct DownloadBarWatch {
    kind: DownloadKind,
    rows: LatestRows<BatchBar<String>>,
    downloads: ReleaseTransfersWatch<DownloadTransfer>,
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
        Self { kind, rows: LatestRows::new(rows), downloads, downloaded: BTreeMap::new() }
    }

    /// Waits until the query reads, or a release downloading as the line's
    /// kind moves while the query's latest result has rows, and returns the
    /// bar, or the failure that kept the query from reading. Progress of the
    /// other kind's releases changes nothing the bar uses, so it ends no
    /// wait. Returns `None` once the query or the download queue stops
    /// because its store closed.
    pub async fn next_counted(&mut self) -> Option<Counted<Result<f64, DbError>>> {
        loop {
            let mut count = None;
            tokio::select! {
                read = self.rows.next_counted() => {
                    let (read, part) = read?.into_parts();
                    count = part;
                    if let Err(error) = read {
                        return Some(Counted::new(Err(error), count));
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
            if let Some(rows) = self.rows.rows() {
                return Some(Counted::new(Ok(download_bar(rows, &self.downloaded)), count));
            }
        }
    }
}

/// The Syncing changes line's bar, from 0 to 1: the picture batch's while bae
/// sends one of its pictures, as [`upload_bar`] counts a batch; else the bytes
/// sent of the changes the pass sends, or the slots a long pass has read and
/// applied out of twice the slots it reads and then applies. `None` when
/// nothing counts what sync is doing, and the line's bar moves back and forth.
pub(crate) fn syncing_bar(
    pictures: &BatchBar<coven::FileId>,
    sent: &BTreeMap<coven::FileId, coven::TransferProgress>,
    pass: Option<coven::PassProgress>,
) -> Option<f64> {
    if !pictures.moving.is_empty() {
        return Some(upload_bar(pictures, sent));
    }
    match pass? {
        coven::PassProgress::Sending(progress) => {
            Some(bae_transfers::file_progress::fraction(progress))
        }
        coven::PassProgress::Reading { read, applied, total } => {
            Some(bae_types::progress::share_done(read + applied, total.saturating_mul(2)))
        }
    }
}

/// The Syncing changes line's bar for a reader that draws it: once the query
/// first reads, then each time the query, an upload or the pass changes.
pub struct SyncingBarWatch {
    pictures: LatestRows<BatchBar<coven::FileId>>,
    uploads: coven::TransferWatch,
    pass: coven::PassProgressWatch,
    /// How far each file being sent has got, as the upload watch last told
    /// it.
    sent: BTreeMap<coven::FileId, coven::TransferProgress>,
    /// How far the running pass has got, as the pass watch last told it.
    progress: Option<coven::PassProgress>,
}

impl SyncingBarWatch {
    pub(crate) fn of(
        pictures: LiveResults<coven::LiveQuery<BatchBar<coven::FileId>, DbError>>,
        uploads: coven::TransferWatch,
        pass: coven::PassProgressWatch,
    ) -> Self {
        Self {
            pictures: LatestRows::new(pictures),
            uploads,
            pass,
            sent: BTreeMap::new(),
            progress: None,
        }
    }

    /// Waits until the query reads, or an upload or the pass moves while the
    /// query's latest result has rows, and returns the bar, or the failure
    /// that kept the query from reading. Returns `None` once the
    /// query or a watch stops because its store closed.
    pub async fn next_counted(&mut self) -> Option<Counted<Result<Option<f64>, DbError>>> {
        loop {
            let mut count = None;
            tokio::select! {
                read = self.pictures.next_counted() => {
                    let (read, part) = read?.into_parts();
                    count = part;
                    if let Err(error) = read {
                        return Some(Counted::new(Err(error), count));
                    }
                }
                changes = self.uploads.next() => {
                    bae_transfers::file_progress::apply(&mut self.sent, changes?);
                }
                progress = self.pass.next() => {
                    let progress = progress?;
                    #[expect(
                        clippy::read_kept_state,
                        reason = "keeps the pass watch's latest progress, to add it to the picture batch's latest rows each time either changes; the latest value of each input, not a copy of what it sent"
                    )]
                    {
                        self.progress = progress;
                    }
                }
            }
            if let Some(rows) = self.pictures.rows() {
                let bar = syncing_bar(rows, &self.sent, self.progress);
                return Some(Counted::new(Ok(bar), count));
            }
        }
    }
}

/// An Activity line that has a bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityLine {
    Uploads,
    Pins,
    MovingToThisDevice,
    SyncingChanges,
}

/// One line's bar, as its own watch last told it: the share of its work done,
/// from 0 to 1; `None` for a Syncing changes line with nothing to count; or
/// the failure that kept its query from reading.
#[derive(Debug)]
pub struct ActivityBarChange {
    pub line: ActivityLine,
    pub bar: Result<Option<f64>, DbError>,
}

/// Every Activity line's bar for a reader that draws them: each line's own
/// watch tells its bar when that line's rows or progress change.
pub struct ActivityBarsWatch {
    /// Each line's watch, until it ends.
    uploads: Option<UploadBarWatch>,
    pins: Option<DownloadBarWatch>,
    moves: Option<DownloadBarWatch>,
    syncing: Option<SyncingBarWatch>,
}

impl ActivityBarsWatch {
    pub(crate) fn of(
        uploads: UploadBarWatch,
        pins: DownloadBarWatch,
        moves: DownloadBarWatch,
        syncing: SyncingBarWatch,
    ) -> Self {
        Self {
            uploads: Some(uploads),
            pins: Some(pins),
            moves: Some(moves),
            syncing: Some(syncing),
        }
    }

    /// Waits until a line's watch tells its bar, and returns the line with
    /// it. A line whose watch ended tells nothing more, and the other lines
    /// go on. Once the four have ended, the call waits until its caller
    /// drops it.
    pub async fn next_counted(&mut self) -> Counted<ActivityBarChange> {
        loop {
            // A line with no watch answers no branch.
            let (line, bar) = tokio::select! {
                Some(bar) = async { Some(self.uploads.as_mut()?.next_counted().await) } => {
                    (ActivityLine::Uploads, bar.map(counted_share))
                }
                Some(bar) = async { Some(self.pins.as_mut()?.next_counted().await) } => {
                    (ActivityLine::Pins, bar.map(counted_share))
                }
                Some(bar) = async { Some(self.moves.as_mut()?.next_counted().await) } => {
                    (ActivityLine::MovingToThisDevice, bar.map(counted_share))
                }
                Some(bar) = async { Some(self.syncing.as_mut()?.next_counted().await) } => {
                    (ActivityLine::SyncingChanges, bar)
                }
                else => std::future::pending().await,
            };
            let Some(bar) = bar else {
                match line {
                    ActivityLine::Uploads => self.uploads = None,
                    ActivityLine::Pins => self.pins = None,
                    ActivityLine::MovingToThisDevice => self.moves = None,
                    ActivityLine::SyncingChanges => self.syncing = None,
                }
                continue;
            };
            return bar.map(|bar| ActivityBarChange { line, bar });
        }
    }
}

/// A transfer line's bar, which always has a share.
fn counted_share(bar: Counted<Result<f64, DbError>>) -> Counted<Result<Option<f64>, DbError>> {
    bar.map(|bar| bar.map(Some))
}

#[cfg(test)]
#[path = "activity_bars_tests.rs"]
mod tests;
