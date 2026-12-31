//! What the downloads of people's data ask with: the catalogs as this device
//! may ask them, at the servers picked, and the library's languages.

use bae_catalogs::providers::{Awaiting, CatalogSession};
use bae_catalogs::rate_limiter::CallWork;
#[cfg(desktop)]
use bae_diagnostics::CategorizedError;
use bae_records::{DownloadSessionError, DownloadSources};
use bae_store::DbError;
use std::collections::BTreeSet;

/// The open library's parts that answer a download.
pub(crate) struct LibraryDownloadSources {
    /// The catalogs, with Discogs as the stored key allows.
    #[cfg(desktop)]
    catalogs: bae_import::CatalogSessions,
    /// The providers a phone asks, which stores no Discogs key.
    #[cfg(not(desktop))]
    providers: bae_catalogs::providers::Providers,
    /// Where the servers a phone's preferences pick are read.
    #[cfg(not(desktop))]
    store: bae_store::Store,
    profiles: bae_members::Profiles,
}

impl LibraryDownloadSources {
    pub(crate) fn new(
        #[cfg(desktop)] catalogs: bae_import::CatalogSessions,
        #[cfg(not(desktop))] providers: bae_catalogs::providers::Providers,
        #[cfg(not(desktop))] store: bae_store::Store,
        profiles: bae_members::Profiles,
    ) -> Self {
        Self {
            #[cfg(desktop)]
            catalogs,
            #[cfg(not(desktop))]
            providers,
            #[cfg(not(desktop))]
            store,
            profiles,
        }
    }
}

#[async_trait::async_trait]
impl DownloadSources for LibraryDownloadSources {
    async fn session(&self) -> Result<CatalogSession, DownloadSessionError> {
        #[cfg(desktop)]
        {
            self.catalogs.session_for(None).await.map_err(|error| {
                use bae_import::CatalogSessionError as E;
                match error {
                    E::Preferences(error) => DownloadSessionError::Preferences(error),
                    error @ E::Keyring(_) => DownloadSessionError::Keyring(CategorizedError::new(
                        bae_diagnostics::UiErrorCategory::Config,
                        error,
                    )),
                }
            })
        }
        #[cfg(not(desktop))]
        {
            Ok(phone_catalog_session(&self.store, &self.providers).await?)
        }
    }

    async fn languages(&self) -> Result<Vec<String>, DbError> {
        self.profiles.library_languages().await
    }

    fn new_work(&self) -> CallWork {
        #[cfg(desktop)]
        {
            self.catalogs.new_work()
        }
        #[cfg(not(desktop))]
        {
            self.providers.new_work()
        }
    }

    async fn musicbrainz_held_up(&self, work: CallWork, waiting: bool) {
        #[cfg(desktop)]
        {
            self.catalogs.musicbrainz_held_up(work, waiting).await;
        }
        #[cfg(not(desktop))]
        {
            self.providers.musicbrainz_held_up(work, waiting).await;
        }
    }

    fn await_work(&self, by: Awaiting, works: &BTreeSet<CallWork>) {
        #[cfg(desktop)]
        {
            self.catalogs.await_work(by, works);
        }
        #[cfg(not(desktop))]
        {
            self.providers.await_work(by, works);
        }
    }
}

/// The catalogs as a phone asks them: at the servers picked, with no Discogs
/// key, which a phone does not store.
#[cfg(not(desktop))]
pub(crate) async fn phone_catalog_session(
    store: &bae_store::Store,
    providers: &bae_catalogs::providers::Providers,
) -> Result<CatalogSession, DbError> {
    let preferences = bae_preferences::preferences(store).await?;
    let picked = preferences.picked_servers(providers.build_servers());
    Ok(CatalogSession::with_servers(None, picked, providers.clone()))
}
