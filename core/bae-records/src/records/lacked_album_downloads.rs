//! The read of a lacked album's release while its page is open (§2.3, "A lacked album's
//! page"), which keeps it. A read that fails says so to the page, and is tried again after a
//! wait that grows where the failure may pass, and once the device has a network.

use super::person_downloads::{DownloadSessionError, DownloadSources, RETRY};
use super::Records;
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::person_sources::{failure_of, SourceFailure};
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::source_release::SourceRelease;
use bae_catalogs::CatalogError;
use bae_diagnostics::{Diagnostics, OwnedTasks};
use bae_store::DbError;
use std::sync::Arc;
use tokio_util::sync::{CancellationToken, DropGuard};

/// Says that the page of a lacked album is open while it lives, so that bae reads its release.
struct OpenLackedAlbumPage {
    _reading: DropGuard,
}

/// Says which lacked album's page one view of the pages shows now, so that bae reads it.
pub struct LackedAlbumLookedAt {
    pages: LackedAlbumPages,
    open: std::sync::Mutex<Option<(String, OpenLackedAlbumPage)>>,
}

impl LackedAlbumLookedAt {
    /// The view shows the page of the lacked album `item_key`, or none.
    pub fn at(&self, item_key: Option<&str>) {
        let mut open = self.open.lock().unwrap();
        if open.as_ref().map(|(key, _)| key.as_str()) != item_key {
            *open = item_key.map(|key| (key.to_string(), self.pages.open(key)));
        }
    }
}

/// What reading the lacked albums of the open pages takes.
#[derive(Clone)]
pub(super) struct LackedAlbumPages {
    records: Records,
    sources: Arc<dyn DownloadSources>,
    diagnostics: Diagnostics,
    /// What the waits before another try pass on.
    clock: coven::ClockRef,
    /// The reads, which closing the library ends and waits for.
    tasks: OwnedTasks,
}

/// Why a read of a release failed.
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
                tracing::warn!("a lacked album's release could not be read: {error}");
                matches!(failure_of(error), SourceFailure::MayPass)
            }
            Self::Session(DownloadSessionError::Keyring(error)) => {
                tracing::warn!("a lacked album's release is read later: {error}");
                true
            }
            Self::Session(DownloadSessionError::Preferences(error)) => {
                diagnostics.report_failure("read a lacked album's release", &error);
                true
            }
        }
    }
}

impl LackedAlbumPages {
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

    /// The guard of one view of the lacked albums' pages, which shows none until
    /// [`LackedAlbumLookedAt::at`] says so.
    pub(super) fn looked_at(&self) -> LackedAlbumLookedAt {
        LackedAlbumLookedAt { pages: self.clone(), open: Default::default() }
    }

    /// Read the release of the lacked album `item_key` while the guard lives, unless its page
    /// is kept.
    fn open(&self, item_key: &str) -> OpenLackedAlbumPage {
        let stop = self.tasks.stop_token();
        let (pages, item_key, reading) = (self.clone(), item_key.to_string(), stop.clone());
        let started = self.tasks.spawn_to_end(
            "read a lacked album's release",
            async move {
                if let Err(error) = pages.read_until_kept(&item_key, &reading).await {
                    pages.diagnostics.report_failure("keep a lacked album's page", &error);
                }
            },
            |_| {},
        );
        if let Err(closed) = started {
            tracing::debug!("{closed}");
        }
        OpenLackedAlbumPage { _reading: stop.drop_guard() }
    }

    /// Read and keep the release of `item_key`, until it is kept, its read fails for good or
    /// `stop` is cancelled. An error is the library not taking what was read.
    async fn read_until_kept(
        &self,
        item_key: &str,
        stop: &CancellationToken,
    ) -> Result<(), DbError> {
        self.records.clear_lacked_album_failure(item_key).await?;
        if self.records.lacked_album_kept(item_key).await? {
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
                    read = self.read(item_key) => read,
                };
                let may_pass = match read {
                    Ok(release) => match self.records.save_lacked_album(item_key, release).await {
                        Ok(()) => return Ok(()),
                        Err(error) => {
                            self.diagnostics.report_failure("keep a lacked album's page", &error);
                            true
                        }
                    },
                    Err(error) => error.may_pass(&self.diagnostics),
                };
                self.records.fail_lacked_album(item_key).await?;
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
                self.records.clear_lacked_album_failure(item_key).await?;
            }
        }
    }

    async fn read(&self, item_key: &str) -> Result<SourceRelease, ReadError> {
        let session = self.sources.session().await.map_err(ReadError::Session)?;
        session
            .read_listed_album(&ListedAlbumKey::of(item_key), CallClass::REQUESTED)
            .await
            .map_err(ReadError::Catalog)
    }
}
