//! The artists a catalog lists under a name, for a person to pick the one a
//! person's page links (§2.3, "Editing a person"), each with what the catalog
//! says of it.

use crate::catalog::LookupCatalog;
use crate::discogs::client::DiscogsClient;
use crate::providers::Providers;
use crate::rate_limiter::CallClass;
use crate::CatalogError;

/// An artist a catalog's search found. MusicBrainz says an artist's type,
/// country, life span and disambiguation; Discogs says its thumbnail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogArtistMatch {
    pub catalog: LookupCatalog,
    pub record_id: String,
    pub name: String,
    pub disambiguation: Option<String>,
    /// "Person", "Group", ...
    pub kind: Option<String>,
    pub country: Option<String>,
    /// When the artist began or was born, as the catalog writes the date.
    pub begin: Option<String>,
    pub end: Option<String>,
    pub thumbnail: Option<String>,
}

impl CatalogArtistMatch {
    fn named(catalog: LookupCatalog, record_id: String, name: String) -> Self {
        Self {
            catalog,
            record_id,
            name,
            disambiguation: None,
            kind: None,
            country: None,
            begin: None,
            end: None,
            thumbnail: None,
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
                    disambiguation: found.disambiguation,
                    kind: found.kind,
                    country: found.country,
                    begin: found.begin,
                    end: found.end,
                    ..CatalogArtistMatch::named(catalog, found.id, found.name)
                })
                .collect())
        }
        LookupCatalog::Discogs => {
            let client = discogs.ok_or(CatalogError::DiscogsNotConfigured)?;
            let found = client.search_artists(name, CallClass::REQUESTED).await?;
            Ok(found
                .into_iter()
                .map(|found| CatalogArtistMatch {
                    thumbnail: found.thumbnail,
                    ..CatalogArtistMatch::named(catalog, found.id, found.name)
                })
                .collect())
        }
    }
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod tests;
