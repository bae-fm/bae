//! The release that the page of an album the library lacks shows its tracks and credits from
//! (§2.3, "A person's page"): a release group's earliest official release, a Discogs master's
//! main release, or the Discogs release that a list names.

use crate::catalog::{Catalog, LookupCatalog};
use crate::discogs::client::DiscogsClient;
use crate::musicbrainz::MusicBrainz;
use crate::rate_limiter::CallClass;
use crate::records::LookupRef;
use crate::CatalogError;

/// A listed album's catalog id, by what it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListedAlbumKey {
    ReleaseGroup(String),
    DiscogsMaster(String),
    DiscogsRelease(String),
}

impl ListedAlbumKey {
    /// The catalog that lists the album.
    pub fn catalog(&self) -> LookupCatalog {
        match self {
            Self::ReleaseGroup(_) => LookupCatalog::MusicBrainz,
            Self::DiscogsMaster(_) | Self::DiscogsRelease(_) => LookupCatalog::Discogs,
        }
    }

    /// The key that a list's item id names: Discogs' `master:123` or `release:456`, else a
    /// MusicBrainz release group's id.
    pub fn of(item_id: &str) -> Self {
        match item_id.split_once(':') {
            Some(("master", key)) => Self::DiscogsMaster(key.to_owned()),
            Some(("release", key)) => Self::DiscogsRelease(key.to_owned()),
            _ => Self::ReleaseGroup(item_id.to_owned()),
        }
    }
}

/// The release that the page of the listed album `key` reads.
pub(crate) async fn release_of(
    musicbrainz: &MusicBrainz,
    discogs: Option<&DiscogsClient>,
    key: &ListedAlbumKey,
    class: CallClass,
) -> Result<LookupRef, CatalogError> {
    Ok(match key {
        ListedAlbumKey::ReleaseGroup(group) => {
            let mut releases = Vec::new();
            loop {
                let (page, count) =
                    musicbrainz.browse_group_releases(group, releases.len(), class).await?;
                let ended = page.is_empty();
                releases.extend(page);
                if ended || releases.len() >= count {
                    break;
                }
            }
            let first = releases.into_iter().min_by_key(|release| release.rank(false));
            let release = first
                .ok_or_else(|| crate::musicbrainz::MusicBrainzError::NotFound(group.clone()))?;
            LookupRef::new(LookupCatalog::MusicBrainz, release.id)
        }
        ListedAlbumKey::DiscogsMaster(master) => {
            let client = discogs.ok_or(CatalogError::DiscogsNotConfigured)?;
            let (read, _) = client.get_master(master, class).await?;
            let release = read.main_release.ok_or_else(|| CatalogError::SourceData {
                catalog: Catalog::Discogs,
                detail: format!("master {master} names no main release"),
            })?;
            LookupRef::new(LookupCatalog::Discogs, release)
        }
        ListedAlbumKey::DiscogsRelease(release) => {
            LookupRef::new(LookupCatalog::Discogs, release.clone())
        }
    })
}

#[cfg(test)]
#[path = "listed_albums_tests.rs"]
mod tests;
