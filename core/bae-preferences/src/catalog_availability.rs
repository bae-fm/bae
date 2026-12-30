//! Which sources this library asks, built from the stored preferences.

use crate::{DiscogsTokenStatus, DiscogsValidation, LookupCatalogPreferences};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::sources::{AskedSources, BuildSources, CatalogService};

/// Whether a source is asked when the sources are asked together, and when it
/// is not, why not. Core's answer, so no surface re-derives "on and reachable"
/// from a preference plus a key check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceAvailability {
    /// Asked.
    On,
    /// Switched off.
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

/// One source of a catalog and whether this library asks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceAvailability {
    pub catalog: LookupCatalog,
    pub service: CatalogService,
    pub state: SourceAvailability,
}

/// One catalog and whether this library asks any source of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogAvailability {
    pub catalog: LookupCatalog,
    pub state: SourceAvailability,
}

/// Which sources a library of a build with `build`'s sources asks: one entry
/// for each source of each [`LookupCatalog`], each catalog's in the order
/// asked, from the person's choices and the stored Discogs key.
///
/// The one answer every place that asks the sources together reads — a run's
/// provider list, a typed search's per-catalog parts, the switches a surface
/// renders. Two things decide it and they are not the same question: whether
/// the source is switched on, and whether this library holds what it needs.
/// The switch comes first: a source switched off is `Off`, and one switched on
/// without its credential reports `NotConfigured`, which is the surface's cue
/// to ask for it.
pub fn metadata_sources(
    choices: &LookupCatalogPreferences,
    build: BuildSources,
    discogs: Option<DiscogsValidation>,
) -> Vec<ServiceAvailability> {
    LookupCatalog::ALL
        .into_iter()
        .flat_map(|catalog| {
            choices.in_order(build, catalog).into_iter().map(move |service| ServiceAvailability {
                catalog,
                service,
                state: if !choices.is_on(build, catalog, service) {
                    SourceAvailability::Off
                } else if !source_is_configured(catalog, service, discogs) {
                    SourceAvailability::NotConfigured
                } else {
                    SourceAvailability::On
                },
            })
        })
        .collect()
}

/// Whether the library holds the credentials the source needs. A mirror and
/// MusicBrainz's API are open, so they need none; discogs.com needs a key it
/// has not rejected. Total over the sources, so a new one has to state what it
/// needs.
fn source_is_configured(
    catalog: LookupCatalog,
    service: CatalogService,
    discogs: Option<DiscogsValidation>,
) -> bool {
    match (service, catalog) {
        (CatalogService::Mirror, _) => true,
        (CatalogService::Official, LookupCatalog::MusicBrainz) => true,
        (CatalogService::Official, LookupCatalog::Discogs) => {
            DiscogsTokenStatus::of(discogs).is_usable()
        }
    }
}

/// Whether each catalog is asked anywhere, one entry per [`LookupCatalog`]:
/// asked while one of its sources is, waiting for a credential while none is
/// and a source switched on lacks one, and off otherwise.
pub fn catalog_availability(sources: &[ServiceAvailability]) -> Vec<CatalogAvailability> {
    LookupCatalog::ALL
        .into_iter()
        .map(|catalog| {
            let states =
                || sources.iter().filter(|entry| entry.catalog == catalog).map(|entry| entry.state);
            let state = if states().any(SourceAvailability::is_on) {
                SourceAvailability::On
            } else if states().any(|state| state == SourceAvailability::NotConfigured) {
                SourceAvailability::NotConfigured
            } else {
                SourceAvailability::Off
            };
            CatalogAvailability { catalog, state }
        })
        .collect()
}

/// The sources an availability list says to ask, each catalog's in list order.
/// What a run's provider list and a search's dispatch are both a projection of.
pub fn asked_sources(sources: &[ServiceAvailability]) -> AskedSources {
    let of = |catalog| {
        sources
            .iter()
            .filter(|entry| entry.catalog == catalog && entry.state.is_on())
            .map(|entry| entry.service)
            .collect()
    };
    AskedSources::new(of(LookupCatalog::MusicBrainz), of(LookupCatalog::Discogs))
}

/// Whether any catalog is asked at all. With none, Find online has nothing to
/// search: switching off the last source is refused, so a library reaches it
/// only by its last asked source losing its credential.
pub fn asks_a_source(catalogs: &[CatalogAvailability]) -> bool {
    catalogs.iter().any(|entry| entry.state.is_on())
}

/// Whether Discogs wants a key: discogs.com is switched on without a usable
/// one, and no other source of Discogs is asked.
pub fn discogs_wants_a_key(catalogs: &[CatalogAvailability]) -> bool {
    catalogs.iter().any(|entry| {
        entry.catalog == LookupCatalog::Discogs && entry.state == SourceAvailability::NotConfigured
    })
}

/// Whether `service` of `catalog` is the only source this library still asks,
/// so switching it off would leave nothing to ask.
///
/// The rule `PreferencesRow::set_metadata_source_enabled` refuses on, and the
/// rule the bridge greys that source's switch out by — one function, so a
/// switch cannot move on exactly the writes core would turn down, rather than
/// on a surface's own guess at them.
pub fn is_the_only_asked_source(
    sources: &[ServiceAvailability],
    catalog: LookupCatalog,
    service: CatalogService,
) -> bool {
    let mut asked = sources.iter().filter(|entry| entry.state.is_on());
    let only =
        asked.next().is_some_and(|entry| entry.catalog == catalog && entry.service == service);
    only && asked.next().is_none()
}
