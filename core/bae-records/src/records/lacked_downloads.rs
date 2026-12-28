//! The read of something the library lacks while its page is open (§2.3, "A lacked album's
//! page" and "A lacked work's page"), which keeps it. A read that fails says so to the page,
//! and is tried again after a wait that grows where the failure may pass, and once the device
//! has a network.

use super::person_downloads::{DownloadSessionError, DownloadSources, RETRY};
use super::{IdentityWriteError, Records};
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::person_sources::{failure_of, SourceFailure};
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::source_release::{SourceRelease, SourceWork};
use bae_catalogs::CatalogError;
use bae_diagnostics::{Diagnostics, OwnedTasks};
use bae_store::DbError;
use std::sync::Arc;
use tokio_util::sync::{CancellationToken, DropGuard};

/// A page of something the library lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LackedPage {
    /// The page of an album, by the id its lists give it.
    Album(String),
    /// The page of a work, by its MusicBrainz id.
    Work(String),
}

/// Says that a lacked page is open while it lives, so that bae reads what it shows.
struct OpenLackedPage {
    _reading: DropGuard,
}

/// Says which lacked page one view of them shows now, so that bae reads it.
pub struct LackedPageLookedAt {
    pages: LackedPages,
    open: std::sync::Mutex<Option<(LackedPage, OpenLackedPage)>>,
}

impl LackedPageLookedAt {
    /// The view shows `page`, or none.
    pub fn at(&self, page: Option<LackedPage>) {
        let mut open = self.open.lock().unwrap();
        if open.as_ref().map(|(shown, _)| shown) != page.as_ref() {
            *open = page.map(|page| (page.clone(), self.pages.open(page)));
        }
    }
}

/// What reading the lacked pages that are open takes.
#[derive(Clone)]
pub(super) struct LackedPages {
    records: Records,
    sources: Arc<dyn DownloadSources>,
    diagnostics: Diagnostics,
    /// What the waits before another try pass on.
    clock: coven::ClockRef,
    /// The reads, which closing the library ends and waits for.
    tasks: OwnedTasks,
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

impl ReadError {
    /// Whether the same read may succeed later.
    fn may_pass(self, diagnostics: &Diagnostics) -> bool {
        match self {
            Self::Catalog(CatalogError::DiscogsNotConfigured) => false,
            Self::Catalog(error) => {
                tracing::warn!("a lacked page could not be read: {error}");
                matches!(failure_of(error), SourceFailure::MayPass)
            }
            Self::Session(DownloadSessionError::Keyring(error)) => {
                tracing::warn!("a lacked page is read later: {error}");
                true
            }
            Self::Session(DownloadSessionError::Preferences(error)) => {
                diagnostics.report_failure("read a lacked page", &error);
                true
            }
        }
    }
}

impl LackedPages {
    /// The reads that ask through `sources`, keep what they read in `records`, wait on
    /// `clock` before another try and run among `tasks`.
    pub(super) fn new(
        records: Records,
        sources: Arc<dyn DownloadSources>,
        diagnostics: Diagnostics,
        clock: coven::ClockRef,
        tasks: OwnedTasks,
    ) -> Self {
        Self { records, sources, diagnostics, clock, tasks }
    }

    /// The guard of one view of the lacked pages, which shows none until
    /// [`LackedPageLookedAt::at`] says so.
    pub(super) fn looked_at(&self) -> LackedPageLookedAt {
        LackedPageLookedAt { pages: self.clone(), open: Default::default() }
    }

    /// Read `page` while the guard lives, unless it is kept.
    fn open(&self, page: LackedPage) -> OpenLackedPage {
        let stop = self.tasks.stop_token();
        let (pages, reading) = (self.clone(), stop.clone());
        let started = self.tasks.spawn_to_end(
            "read a lacked page",
            async move {
                if let Err(error) = pages.read_until_kept(&page, &reading).await {
                    pages.diagnostics.report_failure("keep a lacked page", &error);
                }
            },
            |_| {},
        );
        if let Err(closed) = started {
            tracing::debug!("{closed}");
        }
        OpenLackedPage { _reading: stop.drop_guard() }
    }

    /// Read and keep `page`, until it is kept, its read fails for good or `stop` is
    /// cancelled. An error is the library not taking what was read.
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
        let mut online = true;
        let mut failures = 0;
        loop {
            if online {
                let read = tokio::select! {
                    () = stop.cancelled() => return Ok(()),
                    read = self.read(page) => read,
                };
                let may_pass = match read {
                    Ok(read) => match self.keep(read).await {
                        Ok(()) => return Ok(()),
                        Err(error) => {
                            self.diagnostics.report_failure("keep a lacked page", &error);
                            true
                        }
                    },
                    Err(error) => error.may_pass(&self.diagnostics),
                };
                self.fail(page).await?;
                if !may_pass {
                    return Ok(());
                }
                failures += 1;
            }
            let waited = self.clock.deadline(RETRY.drawn_wait(failures.max(1)));
            tokio::select! {
                () = stop.cancelled() => return Ok(()),
                () = waited, if online => {}
                Some(usable) = network.next() => online = usable? != Some(false),
            }
            if online {
                self.clear_failure(page).await?;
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

    async fn fail(&self, page: &LackedPage) -> Result<(), DbError> {
        match page {
            LackedPage::Album(item_key) => self.records.fail_lacked_album(item_key).await,
            LackedPage::Work(work_key) => self.records.fail_lacked_work(work_key).await,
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

    async fn keep(&self, read: LackedRead) -> Result<(), IdentityWriteError> {
        match read {
            LackedRead::Album { item_key, release } => {
                self.records.save_lacked_album(&item_key, release).await
            }
            LackedRead::Work { work_key, work } => {
                self.records.save_lacked_work(&work_key, work).await
            }
        }
    }
}
