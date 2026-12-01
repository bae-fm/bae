//! A person's page asks the catalogs: what each linked source says of them,
//! the artists a catalog lists under a name, and a picture a source shows,
//! kept for the person.

use super::*;
use bae_catalogs::artist_search::CatalogArtistMatch;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::person_sources::{PersonSourcesRequest, SourcesSnapshot};
use bae_catalogs::providers::CatalogSession;

/// Why a person's page could not ask the catalogs.
#[derive(Debug, thiserror::Error)]
pub enum PersonCatalogError {
    #[error(transparent)]
    Database(#[from] bae_store::DbError),
    /// The device's language is no language tag.
    #[error(transparent)]
    Language(#[from] bae_util::name_key::InvalidLanguage),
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

/// What each source says of a person, as the asks of the sources publish it:
/// the states as they stand once they differ from the last pull's, the first
/// at once.
pub struct PersonSourcesWatch {
    pulled: tokio::sync::Mutex<PulledSources>,
    stop: bae_library::CancellationToken,
}

struct PulledSources {
    states: tokio::sync::watch::Receiver<SourcesSnapshot>,
    /// Whether the states as they stood at the start were handed out.
    first_given: bool,
}

/// The asks of the sources ended: every source answered, the pull was
/// cancelled or the library closed.
#[derive(Debug, thiserror::Error)]
#[error("the asks of the sources ended")]
pub struct SourcesEnded;

impl PersonSourcesWatch {
    /// The sources' states as they stand once they differ from the last
    /// pull's, the first at once.
    pub async fn next(&self) -> Result<SourcesSnapshot, SourcesEnded> {
        let mut pulled = self.pulled.lock().await;
        if pulled.first_given {
            pulled.states.changed().await.map_err(|_ended| SourcesEnded)?;
        }
        pulled.first_given = true;
        let states = pulled.states.borrow_and_update().clone();
        Ok(states)
    }

    /// End the asks: nothing more is requested.
    pub fn cancel(&self) {
        self.stop.cancel();
    }
}

impl Drop for PersonSourcesWatch {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}

impl PersonCatalogError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::Language(_) => C::Config,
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
    /// the person, bios in the device's language and the library's.
    pub async fn subscribe_person_sources(
        &self,
        artist_id: &str,
        device_language: &str,
    ) -> Result<PersonSourcesWatch, PersonCatalogError> {
        let device = bae_util::name_key::NameKeys::for_language(device_language)?.tag().to_string();
        let linked = self
            .inner
            .views
            .person_linked_records(artist_id)
            .await?
            .ok_or_else(|| PersonCatalogError::ArtistMissing(artist_id.to_string()))?;
        let mut languages = vec![device];
        for language in self.inner.people.library_languages().await? {
            if !languages.contains(&language) {
                languages.push(language);
            }
        }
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
        Ok(PersonSourcesWatch {
            pulled: tokio::sync::Mutex::new(PulledSources { states, first_given: false }),
            stop,
        })
    }

    /// The artists `catalog` lists under `name`.
    pub async fn search_catalog_artists(
        &self,
        catalog: LookupCatalog,
        name: &str,
    ) -> Result<Vec<CatalogArtistMatch>, PersonCatalogError> {
        Ok(self.person_catalog_session().await?.search_artists(catalog, name).await?)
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
