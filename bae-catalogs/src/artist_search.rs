//! The artists a catalog lists under a name, for a person to pick the one a
//! person's page links (§2.3, "Editing a person"), each with what the catalog
//! says of it, and the people the catalogs find for a name typed into an
//! artist picker.

use crate::catalog::LookupCatalog;
use crate::discogs::client::DiscogsClient;
use crate::musicbrainz::MbArtistSays;
use crate::providers::Providers;
use crate::rate_limiter::CallClass;
use crate::CatalogError;

/// An artist a catalog's search found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogArtistMatch {
    pub record_id: String,
    pub name: String,
    pub says: CatalogSays,
}

/// What a catalog says of an artist its search found: each catalog says its
/// own things.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogSays {
    /// MusicBrainz says an artist's type, country, life span and
    /// disambiguation.
    MusicBrainz(MbArtistSays),
    /// Discogs says an artist's thumbnail.
    Discogs { thumbnail: Option<String> },
}

/// Where a search of a catalog's artists stands, as a screen shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogSearchState {
    Searching,
    /// The artists the catalog lists, best match first; none when it lists
    /// none.
    Found(Vec<CatalogArtistMatch>),
    /// The catalog is Discogs, which cannot be searched without a stored key.
    NeedsKey,
    /// The catalog could not be reached, or answered with an error.
    Unreachable,
}

impl CatalogSearchState {
    /// The state a finished search leaves: its artists, the missing Discogs
    /// key, or a catalog out of reach.
    pub fn of(search: Result<Vec<CatalogArtistMatch>, CatalogError>) -> Self {
        match search {
            Ok(found) => Self::Found(found),
            Err(CatalogError::DiscogsNotConfigured) => Self::NeedsKey,
            Err(error) => {
                tracing::warn!("a catalog could not be searched for a person: {error}");
                Self::Unreachable
            }
        }
    }
}

/// The artists `catalog` lists under `name`, best match first. Discogs is
/// asked with `discogs`, the client for the stored key: without one the
/// search is refused. A blank name lists none.
pub async fn search_catalog_artists(
    providers: &Providers,
    discogs: Option<&DiscogsClient>,
    catalog: LookupCatalog,
    name: &str,
) -> Result<Vec<CatalogArtistMatch>, CatalogError> {
    match catalog {
        LookupCatalog::MusicBrainz => {
            let found = providers.search_musicbrainz_artists(name, CallClass::REQUESTED).await?;
            Ok(found
                .into_iter()
                .map(|found| CatalogArtistMatch {
                    record_id: found.id,
                    name: found.name,
                    says: CatalogSays::MusicBrainz(found.says),
                })
                .collect())
        }
        LookupCatalog::Discogs => {
            let client = discogs.ok_or(CatalogError::DiscogsNotConfigured)?;
            let found = client.search_artists(name, CallClass::REQUESTED).await?;
            Ok(found
                .into_iter()
                .map(|found| CatalogArtistMatch {
                    record_id: found.id,
                    name: found.name,
                    says: CatalogSays::Discogs { thumbnail: found.thumbnail },
                })
                .collect())
        }
    }
}

/// How many of each catalog's best matches the artist picker offers for a
/// typed name: a catalog lists many more, and the ones after its best few
/// rarely share the name.
pub const PICKER_MATCHES_PER_CATALOG: usize = 5;

/// A person a catalog found for the name typed into an artist picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogPerson {
    pub catalog: LookupCatalog,
    pub found: CatalogArtistMatch,
}

/// Where the catalogs' search for the name typed into an artist picker
/// stands, as the picker shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogPeopleState {
    Searching,
    /// The people the catalogs that answered found, MusicBrainz's first, and
    /// the catalogs bae could not reach, in `LookupCatalog::ALL`'s order.
    Answered {
        people: Vec<CatalogPerson>,
        unreachable: Vec<LookupCatalog>,
    },
}

impl CatalogPeopleState {
    /// The answer that each catalog's finished search leaves: its first
    /// [`PICKER_MATCHES_PER_CATALOG`] people, or the catalog named as one
    /// bae could not reach. Discogs refused for want of a stored key is no
    /// catalog the picker asks, so it is neither.
    pub fn of(
        answers: impl IntoIterator<
            Item = (LookupCatalog, Result<Vec<CatalogArtistMatch>, CatalogError>),
        >,
    ) -> Self {
        let mut answers: Vec<_> = answers.into_iter().collect();
        answers.sort_by_key(|(catalog, _)| *catalog);
        let mut people = Vec::new();
        let mut unreachable = Vec::new();
        for (catalog, answer) in answers {
            match answer {
                Ok(found) => people.extend(
                    found
                        .into_iter()
                        .take(PICKER_MATCHES_PER_CATALOG)
                        .map(|found| CatalogPerson { catalog, found }),
                ),
                Err(CatalogError::DiscogsNotConfigured) => {}
                Err(error) => {
                    tracing::warn!("{catalog:?} could not be searched for a typed name: {error}");
                    unreachable.push(catalog);
                }
            }
        }
        Self::Answered { people, unreachable }
    }

    /// The state without the people whose record `held` says a library
    /// person holds already, since the picker lists that person among the
    /// library's.
    pub fn without_held(&self, held: impl Fn(LookupCatalog, &str) -> bool) -> Self {
        match self {
            Self::Searching => Self::Searching,
            Self::Answered { people, unreachable } => Self::Answered {
                people: people
                    .iter()
                    .filter(|person| !held(person.catalog, &person.found.record_id))
                    .cloned()
                    .collect(),
                unreachable: unreachable.clone(),
            },
        }
    }

    /// The records of the people the catalogs found, by catalog: none while
    /// they search.
    pub fn records(&self, catalog: LookupCatalog) -> Vec<String> {
        match self {
            Self::Searching => Vec::new(),
            Self::Answered { people, .. } => people
                .iter()
                .filter(|person| person.catalog == catalog)
                .map(|person| person.found.record_id.clone())
                .collect(),
        }
    }
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod tests;
