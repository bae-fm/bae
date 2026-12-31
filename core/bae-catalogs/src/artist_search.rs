//! The artists a catalog lists under a name, for a person to pick the one a
//! person's page links (§2.3, "Editing a person"), each with what the catalog
//! says of it, and the people the catalogs find for a name typed into an
//! artist picker.

use crate::catalog::LookupCatalog;
use crate::discogs::client::DiscogsClient;
use crate::musicbrainz::{MbArtistSays, MusicBrainz};
use crate::providers::Providers;
use crate::rate_limiter::CallClass;
use crate::CatalogError;
use std::convert::Infallible;
use tokio::sync::watch;

/// An artist a catalog's search found.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CatalogArtistMatch {
    pub record_id: String,
    pub name: String,
    pub says: CatalogSays,
}

/// What a catalog says of an artist its search found: each catalog says its
/// own things.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CatalogSays {
    /// MusicBrainz says an artist's type, country, life span and
    /// disambiguation.
    MusicBrainz(MbArtistSays),
    /// Discogs' search says nothing of an artist in words.
    Discogs,
}

/// Where a search of a catalog's artists stands, as a screen shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogSearchState {
    /// The search has not answered; `musicbrainz_busy` while MusicBrainz keeps
    /// it waiting by turning everyone away.
    Searching { musicbrainz_busy: bool },
    /// The artists the catalog lists, best match first; none when it lists
    /// none.
    Found {
        matches: Vec<CatalogArtistMatch>,
        /// The record a picker selects before the person picks one: the best
        /// match's, and none when the catalog lists no artist.
        selected_record_id: Option<String>,
        /// The page of Discogs' search for the name, which the data notice
        /// under the matches opens; none for another catalog and when no
        /// artist is listed.
        discogs_page: Option<url::Url>,
    },
    /// The catalog is Discogs, which cannot be searched without a stored key.
    NeedsKey,
    /// The catalog could not be reached, or answered with an error.
    Unreachable,
}

impl CatalogSearchState {
    /// The state a finished search of `catalog` for `name` leaves: its
    /// artists, the missing Discogs key, or a catalog out of reach.
    pub fn of(
        catalog: LookupCatalog,
        name: &str,
        search: Result<Vec<CatalogArtistMatch>, CatalogError>,
    ) -> Self {
        match search {
            Ok(found) => Self::Found {
                selected_record_id: found.first().map(|best| best.record_id.clone()),
                discogs_page: catalog.discogs_search_page(name).filter(|_| !found.is_empty()),
                matches: found,
            },
            Err(CatalogError::DiscogsNotConfigured) => Self::NeedsKey,
            Err(error) => {
                tracing::warn!("a catalog could not be searched for a person: {error}");
                Self::Unreachable
            }
        }
    }
}

/// Search `catalog` for `name` as [`search_catalog_artists`] does, publishing
/// on `states`, which starts searching, whether MusicBrainz keeps the search
/// waiting by turning everyone away, and then the finished search.
pub(crate) async fn ask_catalog_artists(
    providers: &Providers,
    musicbrainz: &MusicBrainz,
    discogs: Option<&DiscogsClient>,
    catalog: LookupCatalog,
    name: &str,
    states: &watch::Sender<CatalogSearchState>,
) {
    let (class, work) = CallClass::REQUESTED.in_work(|| providers.new_work());
    let say = |musicbrainz_busy| {
        states.send_replace(CatalogSearchState::Searching { musicbrainz_busy });
        std::future::ready(Ok::<(), Infallible>(()))
    };
    let search = search_catalog_artists(musicbrainz, discogs, catalog, name, class);
    let Ok((found, _)) = providers.saying_musicbrainz_waits(work, search, say).await;
    states.send_replace(CatalogSearchState::of(catalog, name, found));
}

/// The artists `catalog` lists under `name`, best match first, at the server
/// picked: `musicbrainz`, or `discogs`, which is none where discogs.com is
/// picked without a key, and the search is then refused. A blank name lists
/// none. Each call is admitted as `class`.
pub async fn search_catalog_artists(
    musicbrainz: &MusicBrainz,
    discogs: Option<&DiscogsClient>,
    catalog: LookupCatalog,
    name: &str,
    class: CallClass,
) -> Result<Vec<CatalogArtistMatch>, CatalogError> {
    match catalog {
        LookupCatalog::MusicBrainz => {
            let found = musicbrainz.search_artists(name, class).await?;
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
            let found = client.search_artists(name, class).await?;
            Ok(found
                .into_iter()
                .map(|found| CatalogArtistMatch {
                    record_id: found.id,
                    name: found.name,
                    says: CatalogSays::Discogs,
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
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CatalogPerson {
    pub catalog: LookupCatalog,
    pub found: CatalogArtistMatch,
}

impl CatalogPerson {
    /// The credit picking the person makes: a new person by the catalog's
    /// name for them, linked to their record.
    pub fn credit(&self) -> crate::credits::ArtistCredit {
        let record = Some(self.found.record_id.clone());
        let (musicbrainz_artist_id, discogs_artist_id) = match self.catalog {
            LookupCatalog::MusicBrainz => (record, None),
            LookupCatalog::Discogs => (None, record),
        };
        crate::credits::ArtistCredit {
            musicbrainz_artist_id,
            discogs_artist_id,
            ..crate::credits::ArtistCredit::named(self.found.name.clone())
        }
    }
}

/// The people the catalogs found that an artist picker lists, as the read of
/// which of them the library doesn't hold answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownCatalogPeople {
    people: Vec<CatalogPerson>,
    /// Whether Discogs found one of them.
    from_discogs: bool,
}

impl ShownCatalogPeople {
    pub fn new(people: Vec<CatalogPerson>) -> Self {
        let from_discogs = people.iter().any(|person| person.catalog == LookupCatalog::Discogs);
        Self { people, from_discogs }
    }
}

/// Where the catalogs' search for the name typed into an artist picker
/// stands, as the picker shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogPeopleState {
    /// A catalog has not answered; `musicbrainz_busy` while MusicBrainz keeps
    /// the search waiting by turning everyone away.
    Searching { musicbrainz_busy: bool },
    /// The people the catalogs that answered found, MusicBrainz's first, and
    /// the catalogs bae could not reach, in `LookupCatalog::ALL`'s order.
    Answered {
        people: Vec<CatalogPerson>,
        unreachable: Vec<LookupCatalog>,
        /// The page of Discogs' search for the name, which the data notice
        /// under the people opens; none when Discogs found no person here.
        discogs_page: Option<url::Url>,
    },
}

impl CatalogPeopleState {
    /// The answer that each catalog's finished search for `name` leaves: its
    /// first [`PICKER_MATCHES_PER_CATALOG`] people, or the catalog named as
    /// one bae could not reach.
    pub fn of(
        name: &str,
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
                Err(error) => {
                    tracing::warn!("{catalog:?} could not be searched for a typed name: {error}");
                    unreachable.push(catalog);
                }
            }
        }
        let ShownCatalogPeople { people, from_discogs } = ShownCatalogPeople::new(people);
        let discogs_page =
            LookupCatalog::Discogs.discogs_search_page(name).filter(|_| from_discogs);
        Self::Answered { people, unreachable, discogs_page }
    }

    /// The answer with `shown`, some of the people it found, as its people:
    /// it keeps Discogs' search page only while one of them is Discogs'. A
    /// search still running stays as it is.
    pub fn showing(&self, shown: ShownCatalogPeople) -> Self {
        match self {
            Self::Searching { musicbrainz_busy } => {
                Self::Searching { musicbrainz_busy: *musicbrainz_busy }
            }
            Self::Answered { unreachable, discogs_page, .. } => Self::Answered {
                discogs_page: discogs_page.clone().filter(|_| shown.from_discogs),
                people: shown.people,
                unreachable: unreachable.clone(),
            },
        }
    }

    /// The people the catalogs found: none while they search.
    pub fn people(&self) -> &[CatalogPerson] {
        match self {
            Self::Searching { .. } => &[],
            Self::Answered { people, .. } => people,
        }
    }
}

/// Search each of `catalogs` for `name` as [`search_catalog_artists`] does,
/// publishing on `states`, which starts searching, whether MusicBrainz keeps
/// the search waiting by turning everyone away, and then what the catalogs
/// found once each has answered.
pub(crate) async fn ask_catalog_people(
    providers: &Providers,
    musicbrainz: &MusicBrainz,
    discogs: Option<&DiscogsClient>,
    catalogs: &[LookupCatalog],
    name: &str,
    states: &watch::Sender<CatalogPeopleState>,
) {
    let (class, work) = CallClass::REQUESTED.in_work(|| providers.new_work());
    let say = |musicbrainz_busy| {
        states.send_replace(CatalogPeopleState::Searching { musicbrainz_busy });
        std::future::ready(Ok::<(), Infallible>(()))
    };
    let searches = futures_util::future::join_all(catalogs.iter().map(|&catalog| {
        let search = search_catalog_artists(musicbrainz, discogs, catalog, name, class);
        async move { (catalog, search.await) }
    }));
    let Ok((answers, _)) = providers.saying_musicbrainz_waits(work, searches, say).await;
    states.send_replace(CatalogPeopleState::of(name, answers));
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod tests;
