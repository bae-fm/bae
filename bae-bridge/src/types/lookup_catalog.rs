//! The catalogs that answer questions, and their names.

/// A catalog that answers questions — a search, a disc ID, a barcode — and
/// so the one a switch, a run's provider, or a search's part names. Mirrors
/// `bae_catalogs::catalog::LookupCatalog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLookupCatalog {
    MusicBrainz,
    Discogs,
}

mirror_enum! {
    BridgeLookupCatalog = bae_catalogs::catalog::LookupCatalog,
    from_core: pub fn,
    into_core: pub fn,
    variants: { MusicBrainz, Discogs },
}

/// The name of a catalog that answers questions — "MusicBrainz",
/// "Discogs".
///
/// A brand name, so it is not translated and needs no catalog key.
#[uniffi::export]
pub fn bridge_lookup_catalog_name(catalog: crate::types::BridgeLookupCatalog) -> String {
    catalog.into_core().display_name().to_string()
}
