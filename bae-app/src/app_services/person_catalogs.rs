//! A person's page asks the catalogs: what each linked source says of them,
//! the artists a catalog lists under a name, and a picture a source shows,
//! kept for the person.

use super::*;
use bae_catalogs::artist_search::CatalogSearchState;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::person_sources::{PersonSourcesRequest, SourcesSnapshot};
use bae_catalogs::providers::CatalogSession;

/// Why a person's page could not ask the catalogs.
#[derive(Debug, thiserror::Error)]
pub enum PersonCatalogError {
    #[error(transparent)]
    Database(#[from] bae_store::DbError),
    /// The artist is no person of this library.
    #[error("artist {0} is not in the library")]
    ArtistMissing(String),
    #[error(transparent)]
    Catalog(#[from] bae_catalogs::CatalogError),
    /// The stored Discogs key could not be read.
    #[cfg(desktop)]
    #[error(transparent)]
    Session(#[from] bae_import::CatalogSessionError),
    /// A source's picture could not be fetched.
    #[error(transparent)]
    Image(#[from] bae_catalogs::remote_image::RemoteImageError),
    #[error(transparent)]
    Library(#[from] bae_library::LibraryError),
}

/// What each source says of a person, pulled as the asks publish it; once
/// every source has answered, the pulls end, and cancelling them ends the asks.
pub type PersonSourcesWatch = crate::WatchedValues<SourcesSnapshot, SourcesSnapshot>;

/// Where a search of a catalog's artists stands, pulled as it changes.
pub type CatalogSearchWatch = crate::WatchedValues<CatalogSearchState, CatalogSearchState>;

impl PersonCatalogError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::ArtistMissing(_) => C::ChangedMeanwhile,
            Self::Catalog(_) | Self::Image(_) => C::Import,
            #[cfg(desktop)]
            Self::Session(_) => C::Config,
            Self::Library(error) => error.category(),
        }
    }
}

impl AppServices {
    /// The session that asks the catalogs for a person's page: Discogs with
    /// the stored key where this device keeps one, which a phone does not.
    async fn person_catalog_session(&self) -> Result<CatalogSession, PersonCatalogError> {
        #[cfg(desktop)]
        {
            Ok(self.inner.catalogs.session().await?)
        }
        #[cfg(not(desktop))]
        {
            Ok(CatalogSession::new(
                None,
                vec![LookupCatalog::MusicBrainz],
                self.inner.providers.clone(),
            ))
        }
    }

    /// Ask the sources the records `artist_id` links lead to what they say of
    /// the person, bios in each of the library's languages.
    pub async fn subscribe_person_sources(
        &self,
        artist_id: &str,
    ) -> Result<PersonSourcesWatch, PersonCatalogError> {
        let linked = self
            .inner
            .views
            .person_linked_records(artist_id)
            .await?
            .ok_or_else(|| PersonCatalogError::ArtistMissing(artist_id.to_string()))?;
        let languages = self.inner.people.library_languages().await?;
        let record = |catalog| {
            linked
                .iter()
                .find(|record| record.catalog == catalog)
                .map(|record| record.record_id.clone())
        };
        let request = PersonSourcesRequest {
            musicbrainz: record(LookupCatalog::MusicBrainz),
            discogs: record(LookupCatalog::Discogs),
            languages,
        };
        let session = self.person_catalog_session().await?;
        let (sender, states) = tokio::sync::watch::channel(SourcesSnapshot::asking(&request));
        let stop = bae_library::CancellationToken::new();
        self.inner.manager.spawn_stoppable_task(
            "ask a person's sources",
            stop.clone(),
            async move { session.ask_person_sources(request, &sender).await },
            |_| {},
        )?;
        Ok(crate::WatchedValues::new(states, stop, |states| Some(states.clone())))
    }

    /// Search `catalog` for the artists listed under `name`, which the
    /// watch follows from searching to the answer.
    pub async fn subscribe_catalog_artist_search(
        &self,
        catalog: LookupCatalog,
        name: &str,
    ) -> Result<CatalogSearchWatch, PersonCatalogError> {
        let session = self.person_catalog_session().await?;
        let name = name.to_string();
        let (sender, states) = tokio::sync::watch::channel(CatalogSearchState::Searching);
        let stop = bae_library::CancellationToken::new();
        self.inner.manager.spawn_stoppable_task(
            "search a catalog for a person",
            stop.clone(),
            async move {
                let found = session.search_artists(catalog, &name).await;
                sender.send_replace(CatalogSearchState::of(found));
            },
            |_| {},
        )?;
        Ok(crate::WatchedValues::new(states, stop, |state| Some(state.clone())))
    }

    /// Keep the picture at `url`, which a source shows, for the person
    /// `artist_id`. Returns the picture's id.
    pub async fn keep_artist_picture_from_url(
        &self,
        artist_id: &str,
        url: &str,
    ) -> Result<String, PersonCatalogError> {
        let image = self.inner.remote_images.fetch_required(url).await?;
        Ok(self
            .inner
            .manager
            .keep_artist_picture(artist_id, image.bytes, Some(url.to_string()))
            .await?)
    }
}
