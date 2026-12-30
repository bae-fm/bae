//! How identification runs, as the `preferences` row carries it: whether it
//! starts on its own, whether what a run picks
//! unattended is imported, and which sources it asks. The first two are
//! independent: one decides which runs start, the other what any run's
//! unattended pick goes on to do.

use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::sources::{BuildSources, CatalogService};
use serde::{Deserialize, Serialize};

/// Everything a person decides about identification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentificationPreferences {
    /// Whether a release found while this is on is identified on its own.
    /// Changing it affects no candidate already found or queued. Defaults to
    /// `true`.
    pub automatic: bool,
    /// Whether a candidate an identification run settles as auto-importable is
    /// imported straight away — a run started on its own, or one a person
    /// asked for. A release a person picks themselves is theirs to import.
    /// Read as each run settles, so changing it affects no candidate already
    /// settled. Defaults to `false`.
    pub import_when_identified: bool,
    /// Which sources identification asks, and in which order — the automatic
    /// run, the typed search, and every retry.
    pub catalogs: LookupCatalogPreferences,
}

impl Default for IdentificationPreferences {
    fn default() -> Self {
        Self {
            automatic: true,
            import_when_identified: false,
            catalogs: LookupCatalogPreferences::default(),
        }
    }
}

/// What the person chose of where each catalog is asked: a switch for each of
/// its sources and which of them comes first.
///
/// The row has columns per catalog, so the fields are named — but nothing
/// outside the row's reader and writer reads them by name: [`Self::of`] and
/// [`Self::of_mut`] are total over the asked catalogs, so adding one fails the
/// build here rather than silently defaulting. Neither catalog is the main one;
/// a source switched off is not asked by anything that asks the sources
/// together.
///
/// Storing a Discogs key switches discogs.com on
/// ([`crate::Preferences::record_discogs_key`]), and switching discogs.com off
/// clears the key's state
/// ([`crate::PreferencesRow::set_metadata_source_enabled`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookupCatalogPreferences {
    pub musicbrainz: CatalogChoices,
    pub discogs: CatalogChoices,
}

impl LookupCatalogPreferences {
    pub fn of(&self, catalog: LookupCatalog) -> &CatalogChoices {
        match catalog {
            LookupCatalog::MusicBrainz => &self.musicbrainz,
            LookupCatalog::Discogs => &self.discogs,
        }
    }

    pub fn of_mut(&mut self, catalog: LookupCatalog) -> &mut CatalogChoices {
        match catalog {
            LookupCatalog::MusicBrainz => &mut self.musicbrainz,
            LookupCatalog::Discogs => &mut self.discogs,
        }
    }

    /// Whether `service` of `catalog` is switched on in a build with `build`'s
    /// sources: as the person chose, or else as that build starts. A source the
    /// build lacks is off.
    pub fn is_on(
        &self,
        build: BuildSources,
        catalog: LookupCatalog,
        service: CatalogService,
    ) -> bool {
        build.services().contains(&service)
            && self
                .of(catalog)
                .switch(service)
                .unwrap_or_else(|| on_by_default(build, catalog, service))
    }

    /// The services of `catalog` that `build` has, in the order asked.
    pub fn in_order(&self, build: BuildSources, catalog: LookupCatalog) -> Vec<CatalogService> {
        let mut services = build.services().to_vec();
        if let Some(first) = self.of(catalog).first {
            // A stable sort: the chosen one moves ahead, the others keep the
            // build's order.
            services.sort_by_key(|service| *service != first);
        }
        services
    }
}

/// What the person chose for one catalog's sources. `None` is a choice they
/// have not made, where the build's default counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogChoices {
    /// Whether our mirror is switched on.
    pub mirror: Option<bool>,
    /// Whether the catalog's own service is switched on.
    pub official: Option<bool>,
    /// Which of the two is asked first.
    pub first: Option<CatalogService>,
}

impl CatalogChoices {
    /// The switch of `service`, as the person chose it.
    pub fn switch(&self, service: CatalogService) -> Option<bool> {
        match service {
            CatalogService::Mirror => self.mirror,
            CatalogService::Official => self.official,
        }
    }

    /// Choose whether `service` is switched on.
    pub fn set(&mut self, service: CatalogService, on: bool) {
        match service {
            CatalogService::Mirror => self.mirror = Some(on),
            CatalogService::Official => self.official = Some(on),
        }
    }
}

/// Whether a source `build` has is on while the person has made no choice:
/// every source, except discogs.com in a build that has its mirror.
fn on_by_default(build: BuildSources, catalog: LookupCatalog, service: CatalogService) -> bool {
    !matches!(
        (build, catalog, service),
        (BuildSources::MirrorsAndOfficial, LookupCatalog::Discogs, CatalogService::Official)
    )
}
