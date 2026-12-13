//! What a pressing is, as a surface renders it: the typed facts the core reads
//! out of both catalogs (`bae_types::pressing`), and the words each is shown
//! in. A surface never sees a catalog's raw text — a country crosses as its
//! ISO 3166-1 code, which the platform names in the reader's language; every
//! other fact crosses typed, and the functions here say which catalog
//! message or printed term names it.

use bae_bridge_shared::BridgeFactTerm;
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

/// What a list of an album's releases calls one of them, worded. Declares
/// `bae_views::album_detail::WordedReleaseName`.
pub type BridgeReleaseName = bae_views::album_detail::WordedReleaseName;

#[uniffi::remote(Enum)]
pub enum BridgeReleaseName {
    /// The name the person gave it.
    Named { name: String },
    /// No name: its year and media, whichever it states. The media arrive
    /// worded, and the surface joins them after the year.
    Described { year: Option<i32>, media: Vec<BridgeFactTerm> },
    /// No name and nothing to describe it by: its place among the album's
    /// releases, counted from one, worded with `core.release.numbered`.
    Numbered { number: i64 },
}
