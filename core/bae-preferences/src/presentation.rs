use super::{is_the_only_asked_source, ServiceAvailability, SourceAvailability};
use bae_catalogs::{catalog::LookupCatalog, sources::CatalogService};

/// One catalog's sources, in the order the library asks them.
pub struct LookupCatalogSettings {
    pub catalog: LookupCatalog,
    pub sources: Vec<LookupSourceSetting>,
}

/// A source's switch and whether changing it would leave a source to ask.
pub struct LookupSourceSetting {
    pub service: CatalogService,
    pub availability: SourceAvailability,
    pub can_change: bool,
}

/// The switches of `sources`, catalog by catalog, as a settings screen offers
/// them.
pub fn lookup_catalog_settings(sources: &[ServiceAvailability]) -> Vec<LookupCatalogSettings> {
    LookupCatalog::ALL
        .into_iter()
        .map(|catalog| LookupCatalogSettings {
            catalog,
            sources: sources
                .iter()
                .filter(|entry| entry.catalog == catalog)
                .map(|entry| LookupSourceSetting {
                    service: entry.service,
                    availability: entry.state,
                    can_change: !is_the_only_asked_source(sources, catalog, entry.service),
                })
                .collect(),
        })
        .collect()
}
