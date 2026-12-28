//! The read of something the library lacks while its page is open (§2.3, "A lacked album's
//! page" and "A lacked work's page"), which keeps it. A read that fails says why to the
//! page, and is tried again after a wait that grows where the failure may pass, and once
//! the device has a network.

use super::person_downloads::{DownloadSessionError, DownloadSources, RETRY};
use super::{IdentityWriteError, Records};
use bae_catalogs::catalog::Catalog;
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::person_sources::{failure_of, SourceFailure};
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::source_release::{SourceRelease, SourceWork};
use bae_catalogs::CatalogError;
use bae_diagnostics::{Diagnostics, OwnedTasks};
use bae_store::DbError;
use bae_util::task_failure::caught;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio_util::sync::{CancellationToken, DropGuard};

/// A page of something the library lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LackedPage {
    /// The page of an album, by the id its lists give it.
    Album(String),
    /// The page of a work, by its MusicBrainz id.
    Work(String),
}

impl LackedPage {
    /// The catalog that lists what the page shows.
    fn catalog(&self) -> Catalog {
        match self {
            Self::Album(item_key) => ListedAlbumKey::of(item_key).catalog().catalog(),
            Self::Work(_) => Catalog::MusicBrainz,
        }
    }
}

/// Why this device's last read of a lacked page did not keep it, which the page says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LackedFailure {
    /// The catalog did not answer, or was busy. The read is tried again.
    MayPass,
    /// The page is read from Discogs, and this device has no Discogs key.
    NeedsKey,
    /// Discogs refused the key.
    KeyRefused,
    /// The catalog has no such record.
    NoRecord,
    /// bae could not read what the catalog answered, or could not keep it.
    Unreadable,
}

impl LackedFailure {
    const ALL: [Self; 5] =
        [Self::MayPass, Self::NeedsKey, Self::KeyRefused, Self::NoRecord, Self::Unreadable];

    pub(super) fn column(self) -> &'static str {
        match self {
            Self::MayPass => "may_pass",
            Self::NeedsKey => "needs_key",
            Self::KeyRefused => "key_refused",
            Self::NoRecord => "no_record",
            Self::Unreadable => "unreadable",
        }
    }

    /// The failure that a failure table's `column` states.
    pub fn from_column(column: &str) -> Result<Self, DbError> {
        Self::ALL
            .into_iter()
            .find(|failure| failure.column() == column)
            .ok_or_else(|| DbError::unreadable("a lacked page's failure", column))
    }
}

/// The lacked page one view of them shows from now on, or none.
pub(super) struct Shown {
    view: u64,
    page: Option<LackedPage>,
}

/// Where each view of the lacked pages says what it shows.
pub(super) type ShownLackedPages = mpsc::UnboundedSender<Shown>;

/// Says which lacked page one view of them shows now, so that bae reads it.
pub struct LackedPageLookedAt {
    shown: ShownLackedPages,
    view: u64,
}

impl LackedPageLookedAt {
    /// The view `view`, which shows no page until [`Self::at`] says so.
    pub(super) fn new(shown: ShownLackedPages, view: u64) -> Self {
        Self { shown, view }
    }

    /// The view shows `page`, or none.
    pub fn at(&self, page: Option<LackedPage>) {
        if self.shown.send(Shown { view: self.view, page }).is_err() {
            tracing::debug!("the downloads have ended, so a lacked page is not read");
        }
    }
}

impl Drop for LackedPageLookedAt {
    fn drop(&mut self) {
        self.at(None);
    }
}

/// Starts the read of each lacked page a view shows, and ends it once the view shows
/// another or none.
pub(super) struct LackedWorker {
    reads: Reads,
    /// The reads, which closing the library ends and waits for.
    tasks: OwnedTasks,
    shown: mpsc::UnboundedReceiver<Shown>,
}

impl LackedWorker {
    /// The reads of what `shown` says views show, which ask through `sources`, keep what
    /// they read in `records`, wait on `clock` before another try and run among `tasks`.
    pub(super) fn new(
        records: Records,
        sources: Arc<dyn DownloadSources>,
        diagnostics: Diagnostics,
        clock: coven::ClockRef,
        tasks: OwnedTasks,
        shown: mpsc::UnboundedReceiver<Shown>,
    ) -> Self {
        Self { reads: Reads { records, sources, diagnostics, clock }, tasks, shown }
    }

    pub(super) async fn run(mut self) {
        let stop = self.tasks.stop_token();
        // What each view shows, with the guard that ends its read.
        let mut open: HashMap<u64, (LackedPage, DropGuard)> = HashMap::new();
        loop {
            let shown = tokio::select! {
                () = stop.cancelled() => return,
                shown = self.shown.recv() => shown,
            };
            let Some(Shown { view, page }) = shown else { return };
            if open.get(&view).map(|(page, _)| page) == page.as_ref() {
                continue;
            }
            match page {
                Some(page) => {
                    let reading = self.read_while_shown(page.clone());
                    open.insert(view, (page, reading));
                }
                None => {
                    open.remove(&view);
                }
            }
        }
    }

    /// Read `page` until the guard drops.
    fn read_while_shown(&self, page: LackedPage) -> DropGuard {
        let stop = self.tasks.stop_token();
        let (reads, reading) = (self.reads.clone(), stop.clone());
        let started = self.tasks.spawn_to_end(
            "read a lacked page",
            async move { reads.run(page, reading).await },
            |_| {},
        );
        if let Err(closed) = started {
            tracing::debug!("{closed}");
        }
        stop.drop_guard()
    }
}

/// What reading a lacked page takes.
#[derive(Clone)]
struct Reads {
    records: Records,
    sources: Arc<dyn DownloadSources>,
    diagnostics: Diagnostics,
    /// What the waits before another try pass on.
    clock: coven::ClockRef,
}

/// What a catalog answered for a lacked page.
enum LackedRead {
    Album { item_key: String, release: SourceRelease },
    Work { work_key: String, work: SourceWork },
}

/// Why a read of a lacked page failed.
enum ReadError {
    Session(DownloadSessionError),
    Catalog(CatalogError),
}

/// A read that did not keep its page: what the page says of it, the catalog that failed,
/// and whether the read is tried again.
struct Failed {
    failure: LackedFailure,
    catalog: Catalog,
    again: bool,
}

impl Failed {
    fn may_pass(catalog: Catalog) -> Self {
        Self { failure: LackedFailure::MayPass, catalog, again: true }
    }
}

impl Reads {
    /// Read and keep `page`, saying on the page where that ends by a fault of bae's.
    async fn run(self, page: LackedPage, stop: CancellationToken) {
        // Boxed: the future holds every source's read.
        match caught("read a lacked page", Box::pin(self.read_until_kept(&page, &stop))).await {
            Ok(Ok(())) => return,
            Ok(Err(error)) => self.diagnostics.report_failure("keep a lacked page", &error),
            Err(bug) => {
                self.diagnostics.panicked(bug);
            }
        }
        // The page stops saying that bae is fetching it.
        let failed =
            Failed { failure: LackedFailure::Unreadable, catalog: page.catalog(), again: false };
        if let Err(error) = self.fail(&page, &failed).await {
            self.diagnostics.report_failure("say that a lacked page was not read", &error);
        }
    }

    /// Read and keep `page`, until it is kept, its read fails for good or `stop` is
    /// cancelled. An error is the library not taking what the page's state says.
    async fn read_until_kept(
        &self,
        page: &LackedPage,
        stop: &CancellationToken,
    ) -> Result<(), DbError> {
        self.clear_failure(page).await?;
        if self.kept(page).await? {
            return Ok(());
        }
        let store = self.records.store.clone();
        let mut network = store.results(bae_store::network::subscribe_network_usable(&store));
        // The network's state comes before the first read, which would otherwise fail on
        // a device that has none.
        let first = tokio::select! {
            () = stop.cancelled() => return Ok(()),
            first = network.next() => first,
        };
        let Some(first) = first else { return Ok(()) };
        let mut online = self.usable(first).unwrap_or(true);
        let mut failures = 0;
        loop {
            if online {
                let read = tokio::select! {
                    () = stop.cancelled() => return Ok(()),
                    read = self.read(page) => read,
                };
                let failed = match read {
                    Ok(read) => match self.keep(page, read).await {
                        Ok(()) => return Ok(()),
                        Err(failed) => failed,
                    },
                    Err(error) => self.failed(page, error),
                };
                self.fail(page, &failed).await?;
                if !failed.again {
                    return Ok(());
                }
                failures += 1;
            }
            // Until the wait passes on a device with a network, or one that had none gets
            // one.
            let waited = self.clock.deadline(RETRY.drawn_wait(failures.max(1)));
            tokio::pin!(waited);
            loop {
                tokio::select! {
                    () = stop.cancelled() => return Ok(()),
                    () = &mut waited, if online => break,
                    Some(read) = network.next() => {
                        if let Some(usable) = self.usable(read) {
                            let had = std::mem::replace(&mut online, usable);
                            if usable && !had {
                                break;
                            }
                        }
                    }
                }
            }
            self.clear_failure(page).await?;
        }
    }

    /// Whether the device may have a usable network, as `read` of it says; none where the
    /// read failed, which is reported.
    fn usable(&self, read: Result<Option<bool>, DbError>) -> Option<bool> {
        match read {
            Ok(usable) => Some(usable != Some(false)),
            Err(error) => {
                self.diagnostics.report_failure("read the network's state", &error);
                None
            }
        }
    }

    async fn kept(&self, page: &LackedPage) -> Result<bool, DbError> {
        match page {
            LackedPage::Album(item_key) => self.records.lacked_album_kept(item_key).await,
            LackedPage::Work(work_key) => self.records.lacked_work_kept(work_key).await,
        }
    }

    async fn clear_failure(&self, page: &LackedPage) -> Result<(), DbError> {
        match page {
            LackedPage::Album(item_key) => self.records.clear_lacked_album_failure(item_key).await,
            LackedPage::Work(work_key) => self.records.clear_lacked_work_failure(work_key).await,
        }
    }

    async fn fail(&self, page: &LackedPage, failed: &Failed) -> Result<(), DbError> {
        match page {
            LackedPage::Album(item_key) => {
                self.records.fail_lacked_album(item_key, failed.failure, failed.catalog).await
            }
            LackedPage::Work(work_key) => {
                self.records.fail_lacked_work(work_key, failed.failure).await
            }
        }
    }

    async fn read(&self, page: &LackedPage) -> Result<LackedRead, ReadError> {
        let session = self.sources.session().await.map_err(ReadError::Session)?;
        let class = CallClass::REQUESTED;
        match page {
            LackedPage::Album(item_key) => session
                .read_listed_album(&ListedAlbumKey::of(item_key), class)
                .await
                .map(|release| LackedRead::Album { item_key: item_key.clone(), release }),
            LackedPage::Work(work_key) => session
                .read_listed_work(work_key, class)
                .await
                .map(|work| LackedRead::Work { work_key: work_key.clone(), work }),
        }
        .map_err(ReadError::Catalog)
    }

    /// Keep what `read` answered of `page`. A release that went without a page its catalog
    /// may still give is not kept, since a kept page is not read again.
    async fn keep(&self, page: &LackedPage, read: LackedRead) -> Result<(), Failed> {
        let written: Result<(), IdentityWriteError> = match read {
            LackedRead::Album { item_key, release } => {
                if let Some(catalog) = release.may_read_more_from() {
                    return Err(Failed::may_pass(catalog));
                }
                self.records.save_lacked_album(&item_key, release).await
            }
            LackedRead::Work { work_key, work } => {
                self.records.save_lacked_work(&work_key, work).await
            }
        };
        written.map_err(|error| {
            self.diagnostics.report_failure("keep a lacked page", &error);
            Failed { failure: LackedFailure::Unreadable, catalog: page.catalog(), again: true }
        })
    }

    /// What `error` says of the read of `page`.
    fn failed(&self, page: &LackedPage, error: ReadError) -> Failed {
        let catalog = page.catalog();
        match error {
            ReadError::Catalog(error) => {
                tracing::warn!("a lacked page could not be read: {error}");
                let catalog = error.catalog().unwrap_or(catalog);
                let failure = if matches!(error, CatalogError::DiscogsNotConfigured) {
                    LackedFailure::NeedsKey
                } else if error.is_absent() {
                    LackedFailure::NoRecord
                } else {
                    match failure_of(error) {
                        SourceFailure::MayPass => LackedFailure::MayPass,
                        SourceFailure::KeyRefused => LackedFailure::KeyRefused,
                        SourceFailure::Lasting => LackedFailure::Unreadable,
                    }
                };
                Failed { failure, catalog, again: failure == LackedFailure::MayPass }
            }
            ReadError::Session(DownloadSessionError::Keyring(error)) => {
                tracing::warn!("a lacked page is read later: {error}");
                Failed::may_pass(catalog)
            }
            ReadError::Session(DownloadSessionError::Preferences(error)) => {
                self.diagnostics.report_failure("read a lacked page", &error);
                Failed::may_pass(catalog)
            }
        }
    }
}

#[cfg(test)]
#[path = "lacked_downloads_tests.rs"]
mod tests;
