//! The sources a catalog is asked at, and the order a lookup asks them in.
//!
//! A catalog's source is our mirror of it or the catalog's official service.
//! Which sources a build has is the composition root's choice, which
//! [`crate::providers::Providers`] carries; which of those a library asks, and
//! in which order, is the person's ([`AskedSources`]).

use crate::catalog::LookupCatalog;

/// Where one catalog is asked.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum CatalogService {
    /// Our mirror of the catalog, which takes no key, no wait between
    /// requests, and has no pictures of Discogs'.
    Mirror,
    /// The catalog's own service.
    Official,
}

impl CatalogService {
    /// The key a stored choice of which source comes first holds.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mirror => "mirror",
            Self::Official => "official",
        }
    }

    /// The service a stored key names.
    pub fn from_column(value: &str) -> Option<Self> {
        match value {
            "mirror" => Some(Self::Mirror),
            "official" => Some(Self::Official),
            _ => None,
        }
    }
}

/// The sources a build of bae has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildSources {
    /// Our mirrors and the official services.
    MirrorsAndOfficial,
    /// The official services alone.
    Official,
}

impl BuildSources {
    /// Each catalog's services this build has, the one a library asks first
    /// while the person has chosen no order first.
    pub fn services(self) -> &'static [CatalogService] {
        match self {
            Self::MirrorsAndOfficial => &[CatalogService::Mirror, CatalogService::Official],
            Self::Official => &[CatalogService::Official],
        }
    }
}

/// Where in a catalog's order a lookup starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskFrom {
    /// The first source, and the next one where it fails.
    First,
    /// The source after the first one, and the first where that fails: what a
    /// run's second pass asks, once its first found nothing. A catalog with
    /// one source is asked there.
    Next,
}

/// The sources each catalog is asked at, in the order they are asked. A
/// catalog with none is not asked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AskedSources {
    musicbrainz: Vec<CatalogService>,
    discogs: Vec<CatalogService>,
}

impl AskedSources {
    /// The sources of each catalog, each list in the order asked.
    pub fn new(musicbrainz: Vec<CatalogService>, discogs: Vec<CatalogService>) -> Self {
        Self { musicbrainz, discogs }
    }

    /// The official service of each of `catalogs`, and no other source.
    pub fn official(catalogs: &[LookupCatalog]) -> Self {
        let official = |catalog| {
            if catalogs.contains(&catalog) {
                vec![CatalogService::Official]
            } else {
                Vec::new()
            }
        };
        Self::new(official(LookupCatalog::MusicBrainz), official(LookupCatalog::Discogs))
    }

    /// The services `catalog` is asked at, in the order asked.
    pub fn of(&self, catalog: LookupCatalog) -> &[CatalogService] {
        match catalog {
            LookupCatalog::MusicBrainz => &self.musicbrainz,
            LookupCatalog::Discogs => &self.discogs,
        }
    }

    /// The catalogs with a source to ask, in [`LookupCatalog::ALL`] order.
    pub fn catalogs(&self) -> Vec<LookupCatalog> {
        LookupCatalog::ALL.into_iter().filter(|catalog| !self.of(*catalog).is_empty()).collect()
    }

    /// The catalogs with a source after their first.
    pub fn catalogs_with_a_next_source(&self) -> Vec<LookupCatalog> {
        LookupCatalog::ALL.into_iter().filter(|catalog| self.of(*catalog).len() > 1).collect()
    }

    /// These sources without any mirror: what reads that stay on the official
    /// services ask.
    pub fn official_only(&self) -> Self {
        let official = |services: &[CatalogService]| {
            services
                .iter()
                .copied()
                .filter(|service| *service == CatalogService::Official)
                .collect()
        };
        Self::new(official(&self.musicbrainz), official(&self.discogs))
    }
}
