//! What a pressing is, as a surface renders it: the typed facts the core reads
//! out of both catalogs (`bae_types::pressing`), and the words each is shown
//! in. A surface never sees a catalog's raw text — a country crosses as its
//! ISO 3166-1 code, which the platform names in the reader's language; every
//! other fact crosses typed, and the functions here say which catalog
//! message or printed term names it.

/// One label a release is on, with its catalog number. Mirrors
/// `bae_types::pressing::ReleaseLabel`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseLabel {
    pub name: Option<String>,
    pub catalog_number: Option<String>,
}

impl BridgeReleaseLabel {
    #[cfg(desktop)]
    pub(crate) fn from_core(label: bae_types::pressing::ReleaseLabel) -> Self {
        Self {
            name: label.name().map(str::to_string),
            catalog_number: label.catalog_number().map(str::to_string),
        }
    }
}

/// Every ISO 3166-1 country code, for a picker to name and sort.
#[uniffi::export]
pub fn bridge_country_codes() -> Vec<String> {
    bae_types::pressing::Country::all().map(|country| country.code().to_string()).collect()
}
