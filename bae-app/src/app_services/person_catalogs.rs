//! A person's page asks the catalogs: what each linked source says of them,
//! the artists a catalog lists under a name, and a picture a source shows,
//! kept for the person.

use super::*;
use bae_catalogs::artist_search::CatalogSearchState;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::person_sources::{FetchedSource, SourceState};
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

/// A picture a source shows of a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePicture {
    pub url: String,
    /// Whether the library keeps a copy of it for the person.
    pub kept: bool,
}

/// Where one source's pictures stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourcePicturesState {
    Asking,
    /// The pictures the source gives, in its order; none when it gives none.
    Answered(Vec<SourcePicture>),
    NeedsKey,
    Unreachable,
}

/// The pictures every source asked for a person shows, in the order sources
/// show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonSourcePictures {
    pub sources: Vec<(FetchedSource, SourcePicturesState)>,
}

impl PersonSourcePictures {
    /// The pictures `snapshot`'s sources show, each marked kept when one of
    /// `kept_copies`, the addresses the person's kept pictures copy, is its
    /// address.
    fn of(snapshot: &SourcesSnapshot, kept_copies: &std::collections::HashSet<String>) -> Self {
        Self {
            sources: snapshot
                .sources
                .iter()
                .map(|(source, state)| {
                    let state = match state {
                        SourceState::Asking => SourcePicturesState::Asking,
                        SourceState::NeedsKey => SourcePicturesState::NeedsKey,
                        SourceState::Unreachable => SourcePicturesState::Unreachable,
                        SourceState::Answered(values) => SourcePicturesState::Answered(
                            values
                                .pictures
                                .iter()
                                .map(|url| SourcePicture {
                                    kept: kept_copies.contains(url),
                                    url: url.clone(),
                                })
                                .collect(),
                        ),
                    };
                    (*source, state)
                })
                .collect(),
        }
    }
}

/// The source pictures a person's editor offers, pulled as sources answer and
/// as the person keeps pictures; none until both have said something.
pub type PersonSourcePicturesWatch =
    crate::WatchedValues<Option<PersonSourcePictures>, PersonSourcePictures>;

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
        let basis = self
            .inner
            .views
            .person_source_basis(artist_id)
            .await?
            .ok_or_else(|| PersonCatalogError::ArtistMissing(artist_id.to_string()))?;
        let languages = self.inner.people.library_languages().await?;
        let record = |catalog| {
            basis
                .linked
                .iter()
                .find(|record| record.catalog == catalog)
                .map(|record| record.record_id.clone())
        };
        let request = PersonSourcesRequest {
            musicbrainz: record(LookupCatalog::MusicBrainz),
            discogs: record(LookupCatalog::Discogs),
            languages,
            current_name: basis.name,
            current_links: basis.links,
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

    /// The pictures the sources of the person `artist_id` show, each marked
    /// kept once the library keeps a copy, which follows the person's kept
    /// pictures as well as the sources' answers.
    pub async fn subscribe_person_source_pictures(
        &self,
        artist_id: &str,
    ) -> Result<PersonSourcePicturesWatch, PersonCatalogError> {
        let sources = self.subscribe_person_sources(artist_id).await?;
        let kept = self.subscribe_person_pictures(artist_id);
        let (sender, states) = tokio::sync::watch::channel(None);
        let stop = bae_library::CancellationToken::new();
        self.inner.manager.spawn_stoppable_task(
            "follow the source pictures of a person",
            stop.clone(),
            async move {
                let mut snapshot: Option<SourcesSnapshot> = None;
                let mut copies: Option<std::collections::HashSet<String>> = None;
                let mut sources_ended = false;
                loop {
                    tokio::select! {
                        answered = sources.next(), if !sources_ended => match answered {
                            Ok(next) => snapshot = Some(next),
                            // Every source has answered.
                            Err(_) => sources_ended = true,
                        },
                        pictures = kept.next() => match pictures {
                            Ok(pictures) => {
                                copies = Some(
                                    pictures
                                        .pictures
                                        .into_iter()
                                        .filter_map(|picture| picture.origin_url)
                                        .collect(),
                                );
                            }
                            Err(bae_store::live_query::LiveQueryError::Cancelled) => return,
                            Err(bae_store::live_query::LiveQueryError::Query(error)) => {
                                tracing::warn!("a person's kept pictures could not be read: {error}");
                            }
                        },
                    }
                    if let (Some(snapshot), Some(copies)) = (&snapshot, &copies) {
                        sender.send_replace(Some(PersonSourcePictures::of(snapshot, copies)));
                    }
                }
            },
            |_| {},
        )?;
        Ok(crate::WatchedValues::new(states, stop, |pictures| pictures.clone()))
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

#[cfg(test)]
#[path = "person_catalogs_tests.rs"]
mod tests;
