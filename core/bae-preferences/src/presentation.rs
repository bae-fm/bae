use super::{catalog_availability, is_the_only_asked_catalog};
use crate::{DiscogsValidation, LookupCatalogPreferences};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::servers::{BuildServers, CatalogServer};

/// How one catalog is asked, as a settings screen offers it.
pub struct LookupCatalogSettings {
    pub catalog: LookupCatalog,
    /// The server it is asked at, or none where it is switched off.
    pub server: Option<CatalogServer>,
    /// Whether switching it off would leave a catalog to ask.
    pub can_switch: bool,
}

/// How each catalog is asked in a build with `build`'s servers, from the
/// person's choices and the stored Discogs key.
pub fn lookup_catalog_settings(
    choices: &LookupCatalogPreferences,
    build: BuildServers,
    discogs: Option<DiscogsValidation>,
) -> Vec<LookupCatalogSettings> {
    let availability = catalog_availability(choices, build, discogs);
    LookupCatalog::ALL
        .into_iter()
        .map(|catalog| LookupCatalogSettings {
            catalog,
            server: choices.server(build, catalog),
            can_switch: !is_the_only_asked_catalog(&availability, catalog),
        })
        .collect()
}
