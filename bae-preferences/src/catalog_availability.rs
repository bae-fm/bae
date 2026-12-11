//! Which catalogs this library asks, built from the stored preferences.

use crate::{DiscogsTokenStatus, DiscogsValidation, LookupCatalogPreferences};
use bae_catalogs::catalog::LookupCatalog;

/// Whether a source is asked when the sources are asked together, and when it
/// is not, why not. Core's answer, so no surface re-derives "on and reachable"
/// from a preference plus a key check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceAvailability {
    /// Asked.
    On,
    /// Switched off by the person.
    Off,
    /// Switched on, but the source needs a credential this library does not
    /// hold, so it cannot be asked until one is supplied.
    NotConfigured,
}

impl SourceAvailability {
    pub fn is_on(self) -> bool {
        matches!(self, Self::On)
    }
}

/// One source and whether this library asks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogAvailability {
    pub catalog: LookupCatalog,
    pub state: SourceAvailability,
}

/// Which metadata sources a library asks, one entry per [`LookupCatalog`],
/// from the sources the person switched on and the stored Discogs key.
///
/// The one answer every place that asks the sources together reads — a run's
/// provider list, a typed search's per-source parts, the switches a surface
/// renders. Two things decide it and they are not the same question: whether
/// the person wants the source asked, and whether this library holds what it
/// needs. The person's switch comes first: a source switched off is `Off`, and
/// one switched on without its credential reports `NotConfigured`, which is
/// the surface's cue to ask for it.
pub fn metadata_sources(
    switched_on: LookupCatalogPreferences,
    discogs: Option<DiscogsValidation>,
) -> Vec<CatalogAvailability> {
    LookupCatalog::ALL
        .into_iter()
        .map(|catalog| CatalogAvailability {
            catalog,
            state: if !switched_on.enabled(catalog) {
                SourceAvailability::Off
            } else if !source_is_configured(catalog, discogs) {
                SourceAvailability::NotConfigured
            } else {
                SourceAvailability::On
            },
        })
        .collect()
}

/// Whether the library holds the credentials `catalog` needs. MusicBrainz's
/// API is open, so it needs none; Discogs needs a key it has not rejected.
/// Total over the asked catalogs, so a new one has to state what it needs.
fn source_is_configured(catalog: LookupCatalog, discogs: Option<DiscogsValidation>) -> bool {
    match catalog {
        LookupCatalog::MusicBrainz => true,
        LookupCatalog::Discogs => DiscogsTokenStatus::of(discogs).is_usable(),
    }
}

/// The sources an availability list says to ask, in list order. What a run's
/// provider list and a search's dispatch are both a projection of.
pub fn asked_sources(sources: &[CatalogAvailability]) -> Vec<LookupCatalog> {
    sources.iter().filter(|entry| entry.state.is_on()).map(|entry| entry.catalog).collect()
}

/// Whether an availability list asks any source at all. With none, Find
/// online has nothing to search: switching off the last source is refused,
/// so a list reaches it only by its last asked source losing its credential.
pub fn asks_a_source(sources: &[CatalogAvailability]) -> bool {
    sources.iter().any(|entry| entry.state.is_on())
}

/// Whether `source` is the only one this library still asks, so switching it
/// off would leave nothing to ask.
///
/// The rule `LibraryManager::set_metadata_source_enabled` refuses on, and the
/// rule the bridge greys that source's switch out by — one function, so a
/// switch cannot move on exactly the writes core would turn down, rather than
/// on a surface's own guess at them.
pub fn is_the_only_asked_source(sources: &[CatalogAvailability], source: LookupCatalog) -> bool {
    asked_sources(sources) == [source]
}
