//! Which catalogs this library asks, and at which server, built from the
//! stored preferences.

use crate::{DiscogsTokenStatus, DiscogsValidation, LookupCatalogPreferences};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::servers::{AskedServers, BuildServers, CatalogServer};

/// Whether a catalog is asked, and when it is not, why not. Core's answer, so
/// no surface re-derives "on and reachable" from a preference plus a key check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceAvailability {
    /// Asked.
    On,
    /// Switched off.
    Off,
    /// discogs.com is the server picked, and it needs a key this library does
    /// not hold, so it cannot be asked until one is supplied.
    NotConfigured,
}

impl SourceAvailability {
    pub fn is_on(self) -> bool {
        matches!(self, Self::On)
    }
}

/// One catalog and whether this library asks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogAvailability {
    pub catalog: LookupCatalog,
    pub state: SourceAvailability,
}

/// Whether a library of a build with `build`'s servers asks each catalog: one
/// entry per [`LookupCatalog`], from the person's choices and the stored
/// Discogs key.
///
/// The one answer every place that asks the catalogs reads — a run's provider
/// list, a typed search's per-catalog parts, the switches a surface renders.
pub fn catalog_availability(
    choices: &LookupCatalogPreferences,
    build: BuildServers,
    discogs: Option<DiscogsValidation>,
) -> Vec<CatalogAvailability> {
    LookupCatalog::ALL
        .into_iter()
        .map(|catalog| {
            let state = match choices.server(build, catalog) {
                None => SourceAvailability::Off,
                Some(server) if !is_configured(catalog, server, discogs) => {
                    SourceAvailability::NotConfigured
                }
                Some(_) => SourceAvailability::On,
            };
            CatalogAvailability { catalog, state }
        })
        .collect()
}

/// Whether the library holds the credentials the server needs. A mirror and
/// MusicBrainz's API are open, so they need none; discogs.com needs a key it
/// has not rejected. Total over the servers, so a new one has to state what it
/// needs.
fn is_configured(
    catalog: LookupCatalog,
    server: CatalogServer,
    discogs: Option<DiscogsValidation>,
) -> bool {
    match (server, catalog) {
        (CatalogServer::Mirror, _) => true,
        (CatalogServer::Official, LookupCatalog::MusicBrainz) => true,
        (CatalogServer::Official, LookupCatalog::Discogs) => {
            DiscogsTokenStatus::of(discogs).is_usable()
        }
    }
}

/// The server picked for each catalog that is switched on, whether or not the
/// library holds what asking it needs. A session made of these says of
/// discogs.com picked without a key that it wants one.
pub fn picked_servers(choices: &LookupCatalogPreferences, build: BuildServers) -> AskedServers {
    AskedServers::new(
        choices.server(build, LookupCatalog::MusicBrainz),
        choices.server(build, LookupCatalog::Discogs),
    )
}

/// The server each catalog this library asks is asked at.
pub fn asked_servers(
    choices: &LookupCatalogPreferences,
    build: BuildServers,
    discogs: Option<DiscogsValidation>,
) -> AskedServers {
    let availability = catalog_availability(choices, build, discogs);
    let server = |catalog| {
        let asked =
            availability.iter().any(|entry| entry.catalog == catalog && entry.state.is_on());
        choices.server(build, catalog).filter(|_| asked)
    };
    AskedServers::new(server(LookupCatalog::MusicBrainz), server(LookupCatalog::Discogs))
}

/// Whether any catalog is asked at all. With none, Find online has nothing to
/// search: switching off the last catalog is refused, so a library reaches it
/// only by its last asked catalog losing its credential.
pub fn asks_a_source(catalogs: &[CatalogAvailability]) -> bool {
    catalogs.iter().any(|entry| entry.state.is_on())
}

/// Whether Discogs wants a key: discogs.com is the server picked, with no
/// usable one.
pub fn discogs_wants_a_key(catalogs: &[CatalogAvailability]) -> bool {
    catalogs.iter().any(|entry| {
        entry.catalog == LookupCatalog::Discogs && entry.state == SourceAvailability::NotConfigured
    })
}

/// Whether `catalog` is the only one this library still asks, so switching it
/// off would leave nothing to ask.
///
/// The rule `PreferencesRow::set_catalog_enabled` refuses on, and the rule the
/// bridge greys that catalog's switch out by — one function, so a switch
/// cannot move on exactly the writes core would turn down, rather than on a
/// surface's own guess at them.
pub fn is_the_only_asked_catalog(catalogs: &[CatalogAvailability], catalog: LookupCatalog) -> bool {
    let mut asked = catalogs.iter().filter(|entry| entry.state.is_on());
    let only = asked.next().is_some_and(|entry| entry.catalog == catalog);
    only && asked.next().is_none()
}
