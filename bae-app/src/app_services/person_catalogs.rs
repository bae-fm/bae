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
    /// The language is no language tag.
    #[error(transparent)]
    InvalidLanguage(#[from] bae_util::name_key::InvalidLanguage),
}

/// The menus of a person's editor, pulled as the sources answer; once every
/// source has answered, the pulls end, and cancelling them ends the asks.
pub type PersonSourceMenusWatch = crate::WatchedValues<SourcesSnapshot, SourceMenus>;

/// The pictures the sources of a person show, each with whether a picture
/// kept for the person copies it: pulled as the sources answer and as the
/// person's kept pictures change, until it is cancelled.
pub struct PersonSourcePicturesWatch {
    pulls: tokio::sync::Mutex<PicturesPull>,
    stop: bae_library::CancellationToken,
}

/// What a pull of the pictures has seen of its two inputs.
struct PicturesPull {
    snapshots: tokio::sync::watch::Receiver<SourcesSnapshot>,
    /// Whether every source has answered, so the snapshots change no more.
    snapshots_ended: bool,
    kept: bae_store::live_query::LiveValues<bae_views::person_page::KeptPersonPictures>,
    /// The addresses the person's kept pictures copy, once read.
    kept_origins: Option<Vec<String>>,
    /// Whether an input changed since the last pull answered.
    changed: bool,
}

impl PersonSourcePicturesWatch {
    /// The next sections: the first once the kept pictures have been read,
    /// then one after each change of the sources or of the kept pictures.
    pub async fn next(
        &self,
    ) -> Result<SourcePictureSections, bae_store::live_query::LiveQueryError> {
        use bae_store::live_query::LiveQueryError;
        let mut pull = self.pulls.lock().await;
        let pull = &mut *pull;
        loop {
            if pull.changed {
                if let Some(origins) = &pull.kept_origins {
                    pull.changed = false;
                    return Ok(SourcePictureSections::of(&pull.snapshots.borrow(), origins));
                }
            }
            tokio::select! {
                biased;
                () = self.stop.cancelled() => return Err(LiveQueryError::Cancelled),
                changed = pull.snapshots.changed(), if !pull.snapshots_ended => {
                    pull.snapshots_ended = changed.is_err();
                    pull.changed |= changed.is_ok();
                }
                kept = pull.kept.next() => {
                    let kept = kept?;
                    pull.kept_origins =
                        Some(kept.pictures.into_iter().filter_map(|p| p.origin_url).collect());
                    pull.changed = true;
                }
            }
        }
    }

    /// End the pulls and the asks.
    pub fn cancel(&self) {
        self.stop.cancel();
    }
}

impl Drop for PersonSourcePicturesWatch {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}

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
            Self::InvalidLanguage(_) => C::Config,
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

    /// The menus of the editor of the person `artist_id` for the library
    /// language `language`, or the library's first when it is none or the
    /// library does not keep it, as the sources the person's linked records
    /// lead to answer.
    pub async fn subscribe_person_source_menus(
        &self,
        artist_id: &str,
        language: Option<&str>,
    ) -> Result<PersonSourceMenusWatch, PersonCatalogError> {
        let asked = language
            .map(|tag| {
                bae_util::name_key::NameKeys::for_language(tag).map(|keys| keys.tag().to_string())
            })
            .transpose()?;
        self.watch_person_sources(artist_id, move |languages| {
            let language = asked
                .filter(|tag| languages.contains(tag))
                .or_else(|| languages.first().cloned())
                .unwrap_or_default();
            move |snapshot: &SourcesSnapshot| Some(SourceMenus::of(snapshot, &language))
        })
        .await
    }

    /// The pictures the sources the person `artist_id`'s linked records lead
    /// to show, as they answer.
    pub async fn subscribe_person_source_pictures(
        &self,
        artist_id: &str,
    ) -> Result<PersonSourcePicturesWatch, PersonCatalogError> {
        let (mut snapshots, stop, _languages) = self.ask_person_sources(artist_id).await?;
        snapshots.mark_changed();
        let kept = self.subscribe_person_pictures(artist_id);
        Ok(PersonSourcePicturesWatch {
            pulls: tokio::sync::Mutex::new(PicturesPull {
                snapshots,
                snapshots_ended: false,
                kept,
                kept_origins: None,
                changed: false,
            }),
            stop,
        })
    }

    /// Ask the sources the records `artist_id` links lead to what they say of
    /// the person, bios in each of the library's languages, and pull each
    /// state the asks publish as the function `shown` makes from the library's
    /// languages in order turns it.
    async fn watch_person_sources<V, F>(
        &self,
        artist_id: &str,
        shown: impl FnOnce(&[String]) -> F,
    ) -> Result<crate::WatchedValues<SourcesSnapshot, V>, PersonCatalogError>
    where
        F: Fn(&SourcesSnapshot) -> Option<V> + Send + Sync + 'static,
    {
        let (states, stop, languages) = self.ask_person_sources(artist_id).await?;
        Ok(crate::WatchedValues::new(states, stop, shown(&languages)))
    }

    /// Ask the sources the records `artist_id` links lead to what they say of
    /// the person: the states the asks publish, the token that ends them,
    /// and the library's languages in order.
    async fn ask_person_sources(
        &self,
        artist_id: &str,
    ) -> Result<
        (
            tokio::sync::watch::Receiver<SourcesSnapshot>,
            bae_library::CancellationToken,
            Vec<String>,
        ),
        PersonCatalogError,
    > {
        let linked = self
            .inner
            .views
            .person_linked_records(artist_id)
            .await?
            .ok_or_else(|| PersonCatalogError::ArtistMissing(artist_id.to_string()))?;
        let languages = self.inner.people.library_languages().await?;
        let shown_languages = languages.clone();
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
        Ok((states, stop, shown_languages))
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

    /// The bytes of the picture a source shows at `url`, which core fetches
    /// and caches on every platform.
    pub async fn source_picture_bytes(&self, url: &str) -> Result<Vec<u8>, PersonCatalogError> {
        Ok(self.inner.remote_images.fetch_required(url).await?.bytes)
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
