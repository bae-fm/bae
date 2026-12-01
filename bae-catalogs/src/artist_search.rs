//! The artists a catalog lists under a name, for a person to pick the one a
//! person's page links (§2.3, "Editing a person"), each with what the catalog
//! says of it.

use crate::catalog::LookupCatalog;
use crate::discogs::client::DiscogsClient;
use crate::musicbrainz::MbArtistKind;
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
    MusicBrainz {
        disambiguation: Option<String>,
        kind: Option<MbArtistKind>,
        country: Option<String>,
        /// When the artist began or was born, as MusicBrainz writes the date.
        begin: Option<String>,
        end: Option<String>,
    },
    /// Discogs says an artist's thumbnail.
    Discogs { thumbnail: Option<String> },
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
                    says: CatalogSays::MusicBrainz {
                        disambiguation: found.disambiguation,
                        kind: found.kind,
                        country: found.country,
                        begin: found.begin,
                        end: found.end,
                    },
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

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod tests;
