//! What the downloads of people's data ask with: the catalogs as this device
//! may ask them, and the library's languages.

use bae_catalogs::providers::CatalogSession;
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
    profiles: bae_members::Profiles,
}

impl LibraryDownloadSources {
    pub(crate) fn new(
        #[cfg(desktop)] catalogs: bae_import::CatalogSessions,
        #[cfg(not(desktop))] providers: bae_catalogs::providers::Providers,
        profiles: bae_members::Profiles,
    ) -> Self {
        Self {
            #[cfg(desktop)]
            catalogs,
            #[cfg(not(desktop))]
            providers,
            profiles,
        }
    }
}

#[async_trait::async_trait]
impl DownloadSources for LibraryDownloadSources {
    async fn session(&self) -> Result<CatalogSession, DownloadSessionError> {
        #[cfg(desktop)]
        {
            self.catalogs.session().await.map_err(|error| {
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
            Ok(CatalogSession::new(
                None,
                vec![bae_catalogs::catalog::LookupCatalog::MusicBrainz],
                self.providers.clone(),
            ))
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

    fn await_work(&self, works: &BTreeSet<CallWork>) {
        #[cfg(desktop)]
        {
            self.catalogs.await_downloads(works);
        }
        #[cfg(not(desktop))]
        {
            self.providers.await_work(bae_catalogs::providers::Awaiting::PersonDownloads, works);
        }
    }
}
