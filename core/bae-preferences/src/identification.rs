//! How identification runs, as the `preferences` row carries it: whether it
//! starts on its own, whether what a run picks
//! unattended is imported, and the server it asks each catalog at. The first
//! two are independent: one decides which runs start, the other what any run's
//! unattended pick goes on to do.

use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::servers::{BuildServers, CatalogServer};
use serde::{Deserialize, Serialize};

/// Everything a person decides about identification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentificationPreferences {
    /// Whether a release found while this is on is identified on its own.
    /// Changing it affects no candidate already found or queued. Defaults to
    /// `true`.
    pub automatic: bool,
    /// Whether a candidate an identification run settles as auto-importable is
    /// imported straight away — a run started on its own, or one a person
    /// asked for. A release a person picks themselves is theirs to import.
    /// Read as each run settles, so changing it affects no candidate already
    /// settled. Defaults to `false`.
    pub import_when_identified: bool,
    /// The server identification asks each catalog at — the automatic run, the
    /// typed search, and every retry.
    pub catalogs: LookupCatalogPreferences,
}

impl Default for IdentificationPreferences {
    fn default() -> Self {
        Self {
            automatic: true,
            import_when_identified: false,
            catalogs: LookupCatalogPreferences::default(),
        }
    }
}

/// What the person chose of where each catalog is asked. `None` is a choice
/// they have not made, where the build's default counts.
///
/// The row has a column per catalog, so the fields are named — but nothing
/// outside the row's reader and writer reads them by name: [`Self::of`] and
/// [`Self::of_mut`] are total over the asked catalogs, so adding one fails the
/// build here rather than silently defaulting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookupCatalogPreferences {
    pub musicbrainz: Option<ServerChoice>,
    pub discogs: Option<ServerChoice>,
}

impl LookupCatalogPreferences {
    pub fn of(&self, catalog: LookupCatalog) -> Option<ServerChoice> {
        match catalog {
            LookupCatalog::MusicBrainz => self.musicbrainz,
            LookupCatalog::Discogs => self.discogs,
        }
    }

    pub fn of_mut(&mut self, catalog: LookupCatalog) -> &mut Option<ServerChoice> {
        match catalog {
            LookupCatalog::MusicBrainz => &mut self.musicbrainz,
            LookupCatalog::Discogs => &mut self.discogs,
        }
    }

    /// The server `catalog` is asked at in a build with `build`'s servers, or
    /// none where the person switched it off. A build with mirrors asks the
    /// catalog at one of the two, its mirror unless the person picked the
    /// official service. A build without them asks the official service
    /// unless the person switched the catalog off.
    pub fn server(&self, build: BuildServers, catalog: LookupCatalog) -> Option<CatalogServer> {
        match (build, self.of(catalog)) {
            (BuildServers::MirrorsAndOfficial, Some(ServerChoice::Official)) => {
                Some(CatalogServer::Official)
            }
            (BuildServers::MirrorsAndOfficial, None | Some(ServerChoice::Mirror))
            | (BuildServers::MirrorsAndOfficial, Some(ServerChoice::Off)) => {
                Some(CatalogServer::Mirror)
            }
            (BuildServers::Official, Some(ServerChoice::Off)) => None,
            (BuildServers::Official, None | Some(ServerChoice::Mirror))
            | (BuildServers::Official, Some(ServerChoice::Official)) => {
                Some(CatalogServer::Official)
            }
        }
    }
}

/// What a `preferences` column for a catalog's server holds. A build with
/// mirrors writes `Mirror` and `Official`, and one without writes `Official`
/// and `Off`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerChoice {
    Mirror,
    Official,
    Off,
}

impl ServerChoice {
    /// The choice of `server`.
    pub fn of(server: CatalogServer) -> Self {
        match server {
            CatalogServer::Mirror => Self::Mirror,
            CatalogServer::Official => Self::Official,
        }
    }
}
