use super::{is_the_only_asked_source, ServiceAvailability};

/// A source's switch and whether changing it would leave a source to ask.
pub struct LookupCatalogSetting {
    pub availability: ServiceAvailability,
    pub can_change: bool,
}

/// The switch of each of `sources`, as a settings screen offers it.
pub fn lookup_catalog_settings(sources: &[ServiceAvailability]) -> Vec<LookupCatalogSetting> {
    sources
        .iter()
        .map(|entry| LookupCatalogSetting {
            availability: *entry,
            can_change: !is_the_only_asked_source(sources, entry.catalog, entry.service),
        })
        .collect()
}
