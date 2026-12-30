//! What a run asked the catalogs and what each lookup answered, which a check
//! of its answer against the folder's pictures starts from. The check runs as
//! any run does, and each question the first run asked is answered from here,
//! so no catalog is asked it again, whether it answered or failed.
//!
//! The releases are as the catalogs answered them, before their documents were
//! applied: a check reads each release the first run read where that run
//! stored it, and applies the same documents again.

use super::pressings::{FullRead, FullReadState, PressingAnswer, PressingKey, PressingState};
use super::progress::{DiscLookup, ProviderLookup, ValueLookup};
use super::{
    combined, BarcodeProgress, CatalogLookup, CatalogProgress, DiscIdAnswer, DiscidProgress,
    Effect, IdentifyEvent, IsrcProgress, LookupOutcome, LookupResults, LookupState, PressingLookup,
    SearchProgress, SignalsContext, TitleSearch,
};
use crate::LookupChoices;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::{LookupRef, MetadataRef};
use bae_catalogs::search::MetadataResult;
use bae_catalogs::servers::AskedServers;
use bae_catalogs::LookupFailure;
use bae_types::barcode::same_product;
use bae_types::pressing::ReleaseLabel;
use bae_types::text_match::squash;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A run's lookups with their answers, the releases it read, and what it asked
/// them of and by.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunLookups {
    /// The server each catalog was asked at.
    servers: AskedServers,
    /// The person's lookup choices the run started with.
    choices: LookupChoices,
    disc_ids: Vec<DiscLookup>,
    isrcs: Option<IsrcAsked>,
    barcodes: Vec<ValueLookup>,
    catalogs: Vec<CatalogLookup>,
    title_search: Option<TitleAsked>,
    pressings: Vec<PressingLookup>,
    full_reads: Vec<FullRead>,
    reads: Vec<ReleaseAsked>,
    /// The failures among these that go where a check drops the title search.
    title_failures: Vec<TitleFailure>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct IsrcAsked {
    codes: Vec<String>,
    outcome: Result<LookupResults, LookupFailure>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct TitleAsked {
    query: TitleSearch,
    providers: Vec<ProviderLookup>,
}

/// One release the run read, and how its read failed where it did.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct ReleaseAsked {
    release: LookupRef,
    failure: Option<LookupFailure>,
}

/// A failure of what only the releases that the title search found led to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum TitleFailure {
    Read(LookupRef),
    ReadInFull(LookupRef),
    Pressing { source: LookupCatalog, key: PressingKey },
    Number { source: LookupCatalog, number: String },
}

/// The releases that something else than the title search led to.
struct Led<'a>(Vec<&'a MetadataResult>);

impl Led<'_> {
    /// Whether one of them names `release` as the same release elsewhere.
    fn links(&self, release: &LookupRef) -> bool {
        let links = self.0.iter().flat_map(|record| &record.links);
        links.filter_map(MetadataRef::lookup).any(|link| link == *release)
    }

    /// Whether one of them prints the catalog number `number`.
    fn prints(&self, number: &str) -> bool {
        let number = squash(number);
        self.0
            .iter()
            .flat_map(|record| &record.labels)
            .filter_map(ReleaseLabel::catalog_number)
            .any(|printed| squash(printed) == number)
    }

    /// Whether one of them states what `key` asks by.
    fn states(&self, key: &PressingKey) -> bool {
        match key {
            PressingKey::Link { release } => self.links(release),
            PressingKey::Barcode { barcode } => self
                .0
                .iter()
                .flat_map(|record| &record.barcodes)
                .any(|stated| same_product(stated, barcode)),
            PressingKey::CatalogNumber { number, .. } => self.prints(number),
        }
    }
}

/// The failures of a run with a title search that only the releases that
/// search found led to. The run searched by title because the identifiers
/// found nothing, so what else leads to a release is the audio's codes and the
/// numbers the person picked: they lead to what they found, and to what a
/// lookup returned that such a release led to, not to a release that only
/// shares a row with one. A row's barcode search is the barcode's own, whose
/// failure stays whatever led to it.
fn title_failures(
    context: &SignalsContext,
    isrc: &IsrcProgress,
    catalog: &CatalogProgress,
) -> Vec<TitleFailure> {
    let findings = combined(context);
    let pooled: Vec<&MetadataResult> =
        findings.matches.iter().chain(&findings.narrowed_out.matches).collect();
    let picked =
        |number: &str| context.catalog.chosen.iter().any(|chosen| squash(chosen) == squash(number));
    let of_picked = catalog.lookups().iter().filter(|lookup| picked(&lookup.value));
    let mut found: HashSet<LookupRef> = isrc
        .results()
        .iter()
        .map(MetadataResult::release)
        .chain(of_picked.flat_map(CatalogLookup::results).map(|result| result.release()))
        .collect();
    let led = loop {
        let led = Led(pooled
            .iter()
            .copied()
            .filter(|record| found.contains(&record.release()))
            .collect());
        let before = found.len();
        for lookup in context.pressings.iter().filter(|lookup| led.states(&lookup.key)) {
            if let PressingState::Answered(PressingAnswer::Releases(releases)) = &lookup.state {
                found.extend(releases.iter().map(MetadataResult::release));
            }
        }
        let of_printed = catalog.lookups().iter().filter(|lookup| led.prints(&lookup.value));
        found.extend(of_printed.flat_map(CatalogLookup::results).map(|result| result.release()));
        if found.len() == before {
            break led;
        }
    };

    let reads = context.documents.read().iter().filter_map(|reading| {
        let failed = reading.document.is_err() && !found.contains(&reading.release);
        failed.then(|| TitleFailure::Read(reading.release.clone()))
    });
    let full_reads = context.full_reads.iter().filter_map(|read| {
        let failed =
            matches!(read.state, FullReadState::Failed(_)) && !found.contains(&read.release);
        failed.then(|| TitleFailure::ReadInFull(read.release.clone()))
    });
    let pressings = context.pressings.iter().filter_map(|lookup| {
        let stays = matches!(lookup.key, PressingKey::Barcode { .. }) || led.states(&lookup.key);
        let failed = matches!(lookup.state, PressingState::Failed(_)) && !stays;
        failed.then(|| TitleFailure::Pressing { source: lookup.source, key: lookup.key.clone() })
    });
    let numbers = catalog
        .lookups()
        .iter()
        .filter(|lookup| !picked(&lookup.value) && !led.prints(&lookup.value))
        .flat_map(|lookup| {
            let providers = lookup.searches.iter().flat_map(|search| &search.providers);
            providers.filter(|provider| matches!(provider.state, LookupState::Failed { .. })).map(
                |provider| TitleFailure::Number {
                    source: provider.source,
                    number: lookup.value.clone(),
                },
            )
        });
    reads.chain(full_reads).chain(pressings).chain(numbers).collect()
}

/// The answer of a lookup that has one.
fn outcome(state: &LookupState) -> Option<LookupOutcome> {
    match state {
        LookupState::LookingUp => None,
        LookupState::Done { results } => Some(Ok(results.clone())),
        LookupState::Failed { failure } => Some(Err(failure.clone())),
    }
}

/// `source`'s answer among `providers`.
fn answered_by(providers: &[ProviderLookup], source: LookupCatalog) -> Option<LookupOutcome> {
    providers
        .iter()
        .find(|lookup| lookup.source == source)
        .and_then(|lookup| outcome(&lookup.state))
}

impl RunLookups {
    /// What the run whose every lookup has settled asked, `context` holding
    /// what it was started with, its pressings' lookups and its reads.
    pub(super) fn of(
        context: &SignalsContext,
        discid: &DiscidProgress,
        barcode: &BarcodeProgress,
        catalog: &CatalogProgress,
        isrc: &IsrcProgress,
        search: &SearchProgress,
    ) -> Self {
        let isrcs = match isrc {
            IsrcProgress::Done { results } => Some(Ok(results.clone())),
            IsrcProgress::Failed { failure } => Some(Err(failure.clone())),
            IsrcProgress::Reading
            | IsrcProgress::LookingUp
            | IsrcProgress::Skipped
            | IsrcProgress::NotAsked { .. } => None,
        }
        .map(|outcome| IsrcAsked { codes: context.isrc.codes(), outcome });
        let title_search = match (search, &context.search.query) {
            (SearchProgress::Lookups { providers }, Some(query)) => {
                Some(TitleAsked { query: query.clone(), providers: providers.clone() })
            }
            _ => None,
        };
        let title_failures = match title_search {
            Some(_) => title_failures(context, isrc, catalog),
            None => Vec::new(),
        };
        Self {
            title_failures,
            servers: context.servers,
            choices: context.choices.clone(),
            disc_ids: discid.lookups().to_vec(),
            isrcs,
            barcodes: barcode.lookups().to_vec(),
            catalogs: catalog.lookups().to_vec(),
            title_search,
            pressings: context.pressings.clone(),
            full_reads: context.full_reads.clone(),
            reads: context
                .documents
                .read()
                .iter()
                .map(|reading| ReleaseAsked {
                    release: reading.release.clone(),
                    failure: reading.document.as_ref().err().cloned(),
                })
                .collect(),
        }
    }

    /// Lookups of a run that read `releases` and got each.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn that_read(releases: Vec<LookupRef>) -> Self {
        let reads =
            releases.into_iter().map(|release| ReleaseAsked { release, failure: None }).collect();
        Self { reads, ..Self::default() }
    }

    /// What a check that drops the title search is answered from: these
    /// lookups without the failures that go with that search, which it asks
    /// again where something else leads to them.
    pub fn without_title_search(&self) -> Self {
        let mut kept = self.clone();
        for failure in &self.title_failures {
            match failure {
                TitleFailure::Read(release) => kept.reads.retain(|read| read.release != *release),
                TitleFailure::ReadInFull(release) => {
                    kept.full_reads.retain(|read| read.release != *release)
                }
                TitleFailure::Pressing { source, key } => {
                    kept.pressings.retain(|lookup| lookup.source != *source || lookup.key != *key)
                }
                TitleFailure::Number { source, number } => kept
                    .catalogs
                    .iter_mut()
                    .filter(|lookup| lookup.value == *number)
                    .flat_map(|lookup| &mut lookup.searches)
                    .for_each(|search| {
                        search.providers.retain(|provider| {
                            provider.source != *source
                                || !matches!(provider.state, LookupState::Failed { .. })
                        })
                    }),
            }
        }
        kept
    }

    /// Whether a run of `servers` by `choices` asks what this one asked.
    pub fn asked_the_same(&self, servers: AskedServers, choices: &LookupChoices) -> bool {
        self.servers == servers && self.choices == *choices
    }

    /// The words the run searched by; `None` where it made no title search.
    pub fn title_search(&self) -> Option<TitleSearch> {
        self.title_search.as_ref().map(|asked| asked.query.clone())
    }

    /// The releases the run read and got, which stay stored while these
    /// lookups do.
    pub fn releases_read(&self) -> impl Iterator<Item = &LookupRef> {
        self.reads.iter().filter(|read| read.failure.is_none()).map(|read| &read.release)
    }

    /// How the run's read of `release` went; `None` where it did not read it.
    pub fn read_of(&self, release: &LookupRef) -> Option<Result<(), LookupFailure>> {
        self.reads
            .iter()
            .find(|read| read.release == *release)
            .map(|read| read.failure.clone().map_or(Ok(()), Err))
    }

    /// How the run's read in full of `release` went; `None` where it did not
    /// read it in full.
    pub fn read_in_full(&self, release: &LookupRef) -> Option<&FullReadState> {
        self.full_reads.iter().find(|read| read.release == *release).map(|read| &read.state)
    }

    /// The event that answers `effect` as the run was answered; `None` where
    /// the run did not ask it, and for a release read, which is answered from
    /// storage (see [`Self::read_of`] and [`Self::read_in_full`]).
    pub fn answer(&self, effect: &Effect) -> Option<IdentifyEvent> {
        match effect {
            Effect::LookupDiscid { disc_id } => {
                let asked = self.disc_ids.iter().find(|disc| disc.disc_id == *disc_id)?;
                // Without the releases' documents: the run read the ones it
                // offered, which are stored.
                let outcome = outcome(&asked.state)?
                    .map(|results| DiscIdAnswer { results, documents: Vec::new() });
                Some(IdentifyEvent::DiscidLookupAnswered { disc_id: disc_id.clone(), outcome })
            }
            Effect::LookupBarcode { source, barcode } => {
                Some(IdentifyEvent::BarcodeLookupAnswered {
                    source: *source,
                    for_barcode: barcode.clone(),
                    outcome: self.barcode(*source, barcode)?,
                })
            }
            Effect::LookupCatalog { source, catalog, artist } => {
                Some(IdentifyEvent::CatalogLookupAnswered {
                    source: *source,
                    for_catalog: catalog.clone(),
                    artist: artist.clone(),
                    outcome: self.catalog(*source, catalog, artist.as_deref())?,
                })
            }
            Effect::LookupIsrcs { isrcs } => {
                let asked = self.isrcs.as_ref().filter(|asked| asked.codes == *isrcs)?;
                Some(IdentifyEvent::IsrcLookupAnswered { outcome: asked.outcome.clone() })
            }
            Effect::SearchTitle { source, query: _ } => {
                let asked = self.title_search.as_ref()?;
                Some(IdentifyEvent::SearchAnswered {
                    source: *source,
                    outcome: answered_by(&asked.providers, *source)?,
                })
            }
            Effect::LookupPressing { source, key } => Some(IdentifyEvent::PressingLookupAnswered {
                source: *source,
                key: key.clone(),
                outcome: self.pressing(*source, key)?,
            }),
            Effect::ReadReleases { .. }
            | Effect::ReadInFull { .. }
            | Effect::KeepAlbumLinks { .. } => None,
        }
    }

    /// What `source` answered about an offered row's `key`: asked for a row,
    /// or, for a catalog number, searched as a number in effect.
    fn pressing(
        &self,
        source: LookupCatalog,
        key: &PressingKey,
    ) -> Option<Result<PressingAnswer, LookupFailure>> {
        let for_a_row = self
            .pressings
            .iter()
            .find(|lookup| lookup.source == source && lookup.key.asks_what(key));
        match (for_a_row, key) {
            (Some(lookup), _) => match &lookup.state {
                PressingState::LookingUp => None,
                PressingState::Answered(answer) => Some(Ok(answer.clone())),
                PressingState::Failed(failure) => Some(Err(failure.clone())),
            },
            (None, PressingKey::CatalogNumber { number, artist, .. }) => self
                .catalog(source, number, artist.as_deref())
                .map(|outcome| outcome.map(PressingAnswer::Releases)),
            (None, PressingKey::Link { .. } | PressingKey::Barcode { .. }) => None,
        }
    }

    /// What `source` answered about `barcode`: asked as a barcode of the
    /// folder's, or as the barcode an offered row's pressing printed, which is
    /// the same search.
    fn barcode(&self, source: LookupCatalog, barcode: &str) -> Option<LookupOutcome> {
        let as_barcode = self
            .barcodes
            .iter()
            .filter(|lookup| same_product(&lookup.value, barcode))
            .find_map(|lookup| answered_by(&lookup.providers, source));
        as_barcode.or_else(|| {
            let key = PressingKey::Barcode { barcode: barcode.to_string() };
            let asked = self
                .pressings
                .iter()
                .find(|lookup| lookup.source == source && lookup.key.asks_what(&key))?;
            match &asked.state {
                PressingState::LookingUp => None,
                PressingState::Answered(PressingAnswer::Releases(results)) => {
                    Some(Ok(results.clone()))
                }
                // Only a link leads to no page.
                PressingState::Answered(PressingAnswer::NoPage) => None,
                PressingState::Failed(failure) => Some(Err(failure.clone())),
            }
        })
    }

    /// What `source` answered a search of `number` that covers `artist`.
    fn catalog(
        &self,
        source: LookupCatalog,
        number: &str,
        artist: Option<&str>,
    ) -> Option<LookupOutcome> {
        let number = squash(number);
        self.catalogs
            .iter()
            .filter(|lookup| squash(&lookup.value) == number)
            .flat_map(|lookup| &lookup.searches)
            .filter(|search| search.covers(artist))
            .find_map(|search| answered_by(&search.providers, source))
    }
}

#[cfg(test)]
#[path = "lookups_tests.rs"]
mod tests;
