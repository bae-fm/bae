//! The server each catalog is asked at.
//!
//! A catalog's server is our mirror of it or the catalog's official service.
//! Which servers a build has is the composition root's choice, which
//! [`crate::providers::Providers`] carries; which of those a library asks is
//! the person's ([`AskedServers`]).

use crate::catalog::LookupCatalog;
use serde::{Deserialize, Serialize};

/// Where one catalog is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CatalogServer {
    /// Our mirror of the catalog, which takes no key, no wait between
    /// requests, and has no pictures of Discogs'.
    Mirror,
    /// The catalog's own service.
    Official,
}

/// The servers a build of bae has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildServers {
    /// Our mirrors and the official services.
    MirrorsAndOfficial,
    /// The official services alone.
    Official,
}

/// The server each catalog is asked at. A catalog with none is not asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedServers {
    musicbrainz: Option<CatalogServer>,
    discogs: Option<CatalogServer>,
}

impl AskedServers {
    /// The server of each catalog.
    pub fn new(musicbrainz: Option<CatalogServer>, discogs: Option<CatalogServer>) -> Self {
        Self { musicbrainz, discogs }
    }

    /// The official service of each of `catalogs`, and no server for another.
    pub fn official(catalogs: &[LookupCatalog]) -> Self {
        let official = |catalog| catalogs.contains(&catalog).then_some(CatalogServer::Official);
        Self::new(official(LookupCatalog::MusicBrainz), official(LookupCatalog::Discogs))
    }

    /// The server `catalog` is asked at.
    pub fn of(&self, catalog: LookupCatalog) -> Option<CatalogServer> {
        match catalog {
            LookupCatalog::MusicBrainz => self.musicbrainz,
            LookupCatalog::Discogs => self.discogs,
        }
    }

    /// The catalogs with a server to ask, in [`LookupCatalog::ALL`] order.
    pub fn catalogs(&self) -> Vec<LookupCatalog> {
        LookupCatalog::ALL.into_iter().filter(|catalog| self.of(*catalog).is_some()).collect()
    }
}
