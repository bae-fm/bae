use super::{is_the_only_asked_source, CatalogAvailability};

/// A catalog choice and whether changing it would leave a source to ask.
pub struct LookupCatalogSetting {
    pub availability: CatalogAvailability,
    pub can_change: bool,
}

/// The switch of each of `sources`, as a settings screen offers it.
pub fn lookup_catalog_settings(sources: &[CatalogAvailability]) -> Vec<LookupCatalogSetting> {
    sources
        .iter()
        .map(|entry| LookupCatalogSetting {
            availability: *entry,
            can_change: !is_the_only_asked_source(sources, entry.catalog),
        })
        .collect()
}
