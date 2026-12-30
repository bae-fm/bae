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
    BarcodeProgress, CatalogLookup, CatalogProgress, DiscIdAnswer, DiscidProgress, Effect,
    IdentifyEvent, IsrcProgress, LookupOutcome, LookupResults, LookupState, PressingLookup,
    SearchProgress, SignalsContext, TitleSearch,
};
use crate::LookupChoices;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::LookupRef;
use bae_catalogs::servers::AskedServers;
use bae_catalogs::LookupFailure;
use bae_types::barcode::same_product;
use bae_types::text_match::{same_person_name, squash};
use serde::{Deserialize, Serialize};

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
        Self {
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
            Effect::LookupPressing { source, key } => {
                let asked = self
                    .pressings
                    .iter()
                    .find(|lookup| lookup.source == *source && lookup.key.asks_what(key))?;
                let outcome = match &asked.state {
                    PressingState::LookingUp => return None,
                    PressingState::Answered(answer) => Ok(answer.clone()),
                    PressingState::Failed(failure) => Err(failure.clone()),
                };
                Some(IdentifyEvent::PressingLookupAnswered {
                    source: *source,
                    key: key.clone(),
                    outcome,
                })
            }
            Effect::ReadReleases { .. }
            | Effect::ReadInFull { .. }
            | Effect::KeepAlbumLinks { .. } => None,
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

    /// What `source` answered the search of `number` under `artist`: under
    /// that artist, or under none, which returns every artist's releases.
    fn catalog(
        &self,
        source: LookupCatalog,
        number: &str,
        artist: Option<&str>,
    ) -> Option<LookupOutcome> {
        let number = squash(number);
        let searches = || {
            self.catalogs
                .iter()
                .filter(|lookup| squash(&lookup.value) == number)
                .flat_map(|lookup| &lookup.searches)
        };
        let named = |searched: &Option<String>| match (searched, artist) {
            (Some(searched), Some(artist)) => same_person_name(searched, artist),
            (searched, artist) => searched.is_none() && artist.is_none(),
        };
        searches()
            .filter(|search| named(&search.artist))
            .find_map(|search| answered_by(&search.providers, source))
            .or_else(|| {
                searches()
                    .filter(|search| search.covers(artist))
                    .find_map(|search| answered_by(&search.providers, source))
            })
    }
}

#[cfg(test)]
#[path = "lookups_tests.rs"]
mod tests;
