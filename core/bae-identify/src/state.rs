//! The identify pipeline's pure state machine: `step` takes a state and an
//! event and returns the next state and the lookups for the service to run.
//!
//! The run asks each key in effect once of every catalog that answers its
//! kind: the disc ID and the ISRCs of MusicBrainz, the barcodes and the
//! catalog numbers in effect of every catalog, each provider answering for
//! itself. When the folder's own keys and the picked numbers name nothing,
//! the run searches by the candidate's title. Then it goes round (see
//! `rounds`): every answer is pooled and ranked, the offered rows' full
//! documents are read (see [`super::documents`]), and the keys that came into
//! effect — a number a found release carries that the folder states, an
//! offered row's pressing on the catalog it has no record of — are asked,
//! until a round brings no new key and every offered row is read. A row
//! with no MusicBrainz record first has its Discogs release read in full,
//! which asks MusicBrainz which release links it. What the
//! documents state its MusicBrainz albums are on Discogs joins the albums
//! (see [`bae_catalogs::album_links`]); the run combines the results into a
//! terminal state, keeps what it read each album to be, and records the
//! ledger it showed.

use super::combine::{combine_results, Findings};
use super::documents::{DocumentReading, FullReading, ReleaseReading};
use super::view::{run_view, IdentifyRunView};
use crate::signals::{ArtworkScan, AudioFacts, BarcodeSignal, Signals};
use crate::LookupChoices;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::LookupRef;
use bae_catalogs::search::{MetadataResult, SourceFailure};
use bae_catalogs::sources::AskFrom;
use bae_catalogs::{InternalFailure, LookupFailure};

/// One candidate's identify state. Every settled state carries the ledger its
/// run recorded as it ended, `None` when there was nothing to lay out.
#[derive(Clone, Debug, PartialEq)]
pub enum IdentifyState {
    Idle,

    /// Lookups in flight.
    Triangulating {
        discid: DiscidProgress,
        barcode: BarcodeProgress,
        catalog: CatalogProgress,
        isrc: IsrcProgress,
        search: SearchProgress,
        context: SignalsContext,
    },

    /// The run settled on its findings.
    Found {
        findings: Findings,
        track_count: u32,
        ledger: Option<IdentifyRunView>,
        context: SignalsContext,
    },

    NotFoundAnywhere {
        ledger: Option<IdentifyRunView>,
        context: SignalsContext,
    },

    /// No lookup ran — nothing to look up, or nobody was asked about what
    /// there was — so the UI offers manual search rather than "not found".
    ManualOnly {
        track_count: u32,
        ledger: Option<IdentifyRunView>,
        context: SignalsContext,
    },

    /// A lookup failed; carries what the lookups that did answer found.
    Failed {
        failures: Vec<super::IdentifyFailure>,
        findings: Findings,
        track_count: u32,
        ledger: Option<IdentifyRunView>,
        context: SignalsContext,
    },

    /// bae broke on its own side — reading the folder's files, its store, the
    /// library check — and the run ended there. Nothing it had found stands:
    /// what it would have concluded is unknown.
    Error {
        failure: InternalFailure,
        context: SignalsContext,
    },
}

impl IdentifyState {
    /// Where in each catalog's order the lookups a run in this state asks
    /// start: at the first source, or in its second pass at the next.
    pub fn asks_from(&self) -> AskFrom {
        self.context().map_or(AskFrom::First, |context| context.pass.asks_from())
    }

    /// The carried context; `None` only for `Idle`.
    fn context(&self) -> Option<&SignalsContext> {
        match self {
            IdentifyState::Triangulating { context, .. }
            | IdentifyState::Found { context, .. }
            | IdentifyState::NotFoundAnywhere { context, .. }
            | IdentifyState::ManualOnly { context, .. }
            | IdentifyState::Failed { context, .. }
            | IdentifyState::Error { context, .. } => Some(context),
            IdentifyState::Idle => None,
        }
    }

    /// Whether the folder has pictures this run has not read: its clues lack
    /// them, and its answer is to be checked against them.
    pub fn pictures_unread(&self) -> bool {
        self.context().is_some_and(|context| context.artwork == ArtworkScan::Unread)
    }

    /// The audio this state read its offered releases against; `None` for
    /// `Idle` and before the audio is measured.
    pub fn read_audio(&self) -> Option<bae_catalogs::reading::ReadAudio> {
        self.context().and_then(SignalsContext::read_audio)
    }

    /// The candidate's own text this run judged its results against, which a
    /// [`super::TerminalVerdict`] does not keep.
    pub fn candidate_text(&self) -> super::CandidateText {
        self.context().map(|context| context.text.clone()).unwrap_or_default()
    }

    /// The releases this run read the documents of, as their read stores
    /// them: what a write of the rows naming them stores beside those rows.
    pub fn read_releases(&self) -> Vec<bae_catalogs::source_release::SourceRelease> {
        self.context()
            .map(|context| {
                context
                    .documents
                    .read()
                    .iter()
                    .filter_map(|reading| reading.document.as_ref().ok())
                    .map(|document| document.stored.as_ref().clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Whether the run has nothing left in flight.
    pub fn is_terminal(&self) -> bool {
        match self {
            IdentifyState::Found { .. }
            | IdentifyState::NotFoundAnywhere { .. }
            | IdentifyState::ManualOnly { .. }
            | IdentifyState::Failed { .. }
            | IdentifyState::Error { .. } => true,
            IdentifyState::Idle | IdentifyState::Triangulating { .. } => false,
        }
    }

    /// Whether this is a found answer that picks its one pressing without a
    /// person, by the one rule ([`super::fit::unattended_pick`]) the settle
    /// reads that pressing in full by.
    pub fn picks_unattended(&self) -> bool {
        match self {
            IdentifyState::Found { findings, track_count, .. } => super::fit::unattended_pick(
                &findings.matches,
                &findings.pressings,
                findings.medium_conflict,
                *track_count,
            )
            .is_ok(),
            IdentifyState::Idle
            | IdentifyState::Triangulating { .. }
            | IdentifyState::NotFoundAnywhere { .. }
            | IdentifyState::ManualOnly { .. }
            | IdentifyState::Failed { .. }
            | IdentifyState::Error { .. } => false,
        }
    }
}

/// One provider's answer to one lookup.
pub type LookupOutcome = Result<LookupResults, LookupFailure>;

/// What feeds the reducer: triggers, and the answers to its effects.
#[derive(Debug, Clone)]
pub enum IdentifyEvent {
    /// Begin a run. Its catalogs, choices and title are fixed here; a
    /// different one is a different run.
    Started {
        providers: Vec<LookupCatalog>,
        /// The catalogs of `providers` with a source after their first, which
        /// a second pass asks.
        next_sources: Vec<LookupCatalog>,
        choices: LookupChoices,
        title_search: Option<TitleSearch>,
    },
    Cancelled,

    /// The candidate's latest signals, the audio they were read beside, and
    /// where the artwork pass has got to. Snapshots stream, so handling one is
    /// idempotent.
    SignalsUpdated {
        signals: Signals,
        audio: AudioFacts,
        artwork: ArtworkScan,
    },

    /// MusicBrainz answered about one disc ID.
    DiscidLookupAnswered {
        disc_id: String,
        outcome: Result<DiscIdAnswer, LookupFailure>,
    },

    /// One provider answered about one barcode.
    BarcodeLookupAnswered {
        source: LookupCatalog,
        for_barcode: String,
        outcome: LookupOutcome,
    },

    /// One provider answered the search of one catalog number in effect
    /// under `artist`.
    CatalogLookupAnswered {
        source: LookupCatalog,
        for_catalog: String,
        artist: Option<String>,
        outcome: LookupOutcome,
    },

    /// MusicBrainz answered the search by the audio's ISRCs.
    IsrcLookupAnswered {
        outcome: LookupOutcome,
    },

    /// One provider answered the title search.
    SearchAnswered {
        source: LookupCatalog,
        outcome: LookupOutcome,
    },

    /// One catalog answered the lookup of an offered row's pressing.
    PressingLookupAnswered {
        source: LookupCatalog,
        key: PressingKey,
        outcome: Result<PressingAnswer, LookupFailure>,
    },

    /// The documents `Effect::ReadReleases` asked for, record by record.
    ReleasesRead {
        read: Vec<ReleaseReading>,
    },

    /// The Discogs release `Effect::ReadInFull` asked for, or how Discogs
    /// failed to give it.
    FullReadAnswered {
        release: LookupRef,
        outcome: Result<Box<FullReading>, LookupFailure>,
    },

    /// bae broke carrying out one of the run's effects.
    Broke {
        failure: InternalFailure,
    },
}

/// What the service does for a run: the lookups, each answering with an
/// `IdentifyEvent`, and keeping what they found beyond it.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    LookupDiscid {
        disc_id: String,
    },
    LookupBarcode {
        source: LookupCatalog,
        barcode: String,
    },
    /// Search `source` for `catalog`, naming `artist` where it is `Some`.
    LookupCatalog {
        source: LookupCatalog,
        catalog: String,
        artist: Option<String>,
    },
    /// Ask MusicBrainz for the recordings these ISRCs are registered to.
    LookupIsrcs {
        isrcs: Vec<String>,
    },
    /// Ask one provider for the title.
    SearchTitle {
        source: LookupCatalog,
        query: TitleSearch,
    },
    /// Ask `source` for an offered row's pressing by `key`: read the
    /// release a link names, or search by the row's barcode or catalog
    /// number. What it returns is checked against the library as every
    /// lookup's answer is.
    LookupPressing {
        source: LookupCatalog,
        key: PressingKey,
    },
    /// Read and store these records' documents, each from where it says,
    /// reading each one against `audio`.
    ReadReleases {
        releases: Vec<super::documents::ReleaseToRead>,
        audio: bae_catalogs::reading::ReadAudio,
    },
    /// Read and store every page of this Discogs release, reading it against
    /// `audio`: its own, its master's, and what MusicBrainz links to their
    /// addresses.
    ReadInFull {
        release: LookupRef,
        audio: bae_catalogs::reading::ReadAudio,
    },
    /// Keep what these release groups were read to be beyond the run. Nothing
    /// answers it.
    KeepAlbumLinks {
        kept: Vec<(String, Vec<bae_catalogs::records::MetadataRef>)>,
    },
}

/// Drive the state machine one step. `Cancelled` always resets to `Idle`.
pub fn step(state: IdentifyState, event: IdentifyEvent) -> (IdentifyState, Vec<Effect>) {
    if matches!(event, IdentifyEvent::Cancelled) {
        return (IdentifyState::Idle, vec![]);
    }

    match (state, event) {
        (
            IdentifyState::Idle,
            IdentifyEvent::Started { providers, next_sources, choices, title_search },
        ) => {
            let context = SignalsContext::started(providers, next_sources, choices, title_search);
            // Picked numbers are looked up at once, without waiting for a
            // snapshot to offer them again.
            let mut effects = Vec::new();
            let catalog = start_catalog_progress(
                &context.catalog.in_effect(),
                &context.providers,
                &mut effects,
            );
            (
                IdentifyState::Triangulating {
                    discid: DiscidProgress::Computing,
                    barcode: BarcodeProgress::Scanning,
                    catalog,
                    isrc: IsrcProgress::Reading,
                    search: SearchProgress::Pending,
                    context,
                },
                effects,
            )
        }

        (IdentifyState::Triangulating { context, .. }, IdentifyEvent::Broke { failure }) => {
            (IdentifyState::Error { failure, context }, vec![])
        }

        (
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, context },
            IdentifyEvent::SignalsUpdated { signals, audio, artwork },
        ) => {
            apply_signals(discid, barcode, catalog, isrc, search, context, signals, audio, artwork)
        }

        (
            IdentifyState::Triangulating {
                mut discid,
                barcode,
                catalog,
                isrc,
                search,
                mut context,
            },
            IdentifyEvent::DiscidLookupAnswered { disc_id, outcome },
        ) => {
            if let Some(documents) = discid.answer(&disc_id, outcome) {
                context.disc.hold(documents);
            }
            settle_if_ready(IdentifyState::Triangulating {
                discid,
                barcode,
                catalog,
                isrc,
                search,
                context,
            })
        }

        (
            IdentifyState::Triangulating {
                discid,
                barcode: BarcodeProgress::Lookups { mut codes },
                catalog,
                isrc,
                search,
                context,
            },
            IdentifyEvent::BarcodeLookupAnswered { source, for_barcode, outcome },
        ) => {
            if let Some(lookup) = codes.iter_mut().find(|lookup| lookup.value == for_barcode) {
                lookup.answer(source, outcome);
            }
            settle_if_ready(IdentifyState::Triangulating {
                discid,
                barcode: BarcodeProgress::Lookups { codes },
                catalog,
                isrc,
                search,
                context,
            })
        }

        // A number since taken out of the run has no lookup for its answer.
        (
            IdentifyState::Triangulating {
                discid,
                barcode,
                catalog: CatalogProgress::Lookups { mut values },
                isrc,
                search,
                context,
            },
            IdentifyEvent::CatalogLookupAnswered { source, for_catalog, artist, outcome },
        ) => {
            if let Some(lookup) = values.iter_mut().find(|lookup| lookup.value == for_catalog) {
                lookup.answer(source, &artist, outcome);
            }
            settle_if_ready(IdentifyState::Triangulating {
                discid,
                barcode,
                catalog: CatalogProgress::Lookups { values },
                isrc,
                search,
                context,
            })
        }

        (
            IdentifyState::Triangulating {
                discid,
                barcode,
                catalog,
                isrc,
                search: SearchProgress::Lookups { mut providers },
                context,
            },
            IdentifyEvent::SearchAnswered { source, outcome },
        ) => {
            let asked = providers
                .iter_mut()
                .find(|l| l.source == source && l.state == LookupState::LookingUp);
            if let Some(lookup) = asked {
                lookup.state = match outcome {
                    Ok(results) => LookupState::Done { results },
                    Err(failure) => LookupState::Failed { failure },
                };
            }
            settle_if_ready(IdentifyState::Triangulating {
                discid,
                barcode,
                catalog,
                isrc,
                search: SearchProgress::Lookups { providers },
                context,
            })
        }

        (
            IdentifyState::Triangulating {
                discid,
                barcode,
                catalog,
                isrc: IsrcProgress::LookingUp,
                search,
                context,
            },
            IdentifyEvent::IsrcLookupAnswered { outcome },
        ) => settle_if_ready(IdentifyState::Triangulating {
            discid,
            barcode,
            catalog,
            isrc: match outcome {
                Ok(results) => IsrcProgress::Done { results },
                Err(failure) => IsrcProgress::Failed { failure },
            },
            search,
            context,
        }),

        (
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, mut context },
            IdentifyEvent::ReleasesRead { read },
        ) if matches!(context.documents, DocumentReading::Reading(_)) => {
            let mut documents = context.documents.read().to_vec();
            documents.extend(read);
            context.documents = DocumentReading::Read(documents);
            settle_if_ready(IdentifyState::Triangulating {
                discid,
                barcode,
                catalog,
                isrc,
                search,
                context,
            })
        }

        (
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, mut context },
            IdentifyEvent::FullReadAnswered { release, outcome },
        ) => {
            context.answer_full_read(release, outcome);
            settle_if_ready(IdentifyState::Triangulating {
                discid,
                barcode,
                catalog,
                isrc,
                search,
                context,
            })
        }

        (
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, mut context },
            IdentifyEvent::PressingLookupAnswered { source, key, outcome },
        ) => {
            if let Some(lookup) = context
                .pressings
                .iter_mut()
                .find(|lookup| lookup.source == source && lookup.key == key)
            {
                lookup.answer(outcome);
            }
            settle_if_ready(IdentifyState::Triangulating {
                discid,
                barcode,
                catalog,
                isrc,
                search,
                context,
            })
        }

        // A stale answer, or an event this state does not act on.
        (state @ IdentifyState::Triangulating { .. }, _) => (state, vec![]),
        (state, _) => (state, vec![]),
    }
}

/// Fold the latest snapshot in. Each lookup starts once, from its first
/// settled input: the disc ID while `Computing`, the barcodes once `Settled`.
fn apply_signals(
    discid: DiscidProgress,
    barcode: BarcodeProgress,
    catalog: CatalogProgress,
    isrc: IsrcProgress,
    search: SearchProgress,
    mut context: SignalsContext,
    signals: Signals,
    audio: AudioFacts,
    artwork: ArtworkScan,
) -> (IdentifyState, Vec<Effect>) {
    // Reading the folder's files broke: nothing it would have read can be
    // looked up.
    if let Some(failure) = signals.failure() {
        return (IdentifyState::Error { failure: failure.clone(), context }, vec![]);
    }
    let mut effects = Vec::new();
    context.refresh_inputs(&signals, audio, artwork);

    let discid = match (discid, &signals.disc_id) {
        (DiscidProgress::Computing, signal) => {
            start_discid_progress(signal, context.disc.excluded, &context.providers, &mut effects)
        }
        (discid, _) => discid,
    };

    let barcode = match (barcode, &signals.barcode) {
        (BarcodeProgress::Scanning, BarcodeSignal::Settled { .. }) => start_barcode_progress(
            context.barcode.code_values(),
            &context.barcode.excluded,
            true,
            &context.providers,
            &mut effects,
        ),
        (BarcodeProgress::Scanning, BarcodeSignal::Absent) => BarcodeProgress::Skipped,
        (barcode, _) => barcode,
    };

    // A picked number the snapshot no longer offers loses its lookup.
    let catalog = catalog.keeping(|lookup| context.catalog.is_in_effect(&lookup.value));

    let isrc = match isrc {
        IsrcProgress::Reading => {
            start_isrc_progress(context.isrc.codes(), &context.providers, &mut effects)
        }
        isrc => isrc,
    };

    let next = IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, context };

    // A dispatched lookup means nothing can have settled this step.
    if effects.is_empty() {
        settle_if_ready(next)
    } else {
        (next, effects)
    }
}

/// Once every step has settled, record the results and combine them into a
/// terminal state; until then, stay in `Triangulating`.
fn settle_if_ready(state: IdentifyState) -> (IdentifyState, Vec<Effect>) {
    let IdentifyState::Triangulating {
        mut discid,
        mut barcode,
        catalog,
        mut isrc,
        mut search,
        mut context,
    } = state
    else {
        return (state, vec![]);
    };
    // Results are judged against the text, so wait for its final snapshot.
    if !context.text_settled
        || !discid.is_settled()
        || !barcode.is_settled()
        || !catalog.is_settled()
        || !isrc.is_settled()
    {
        return (
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, context },
            vec![],
        );
    }

    context.record_results(&discid, &barcode, &catalog, &isrc);

    // The second pass's identifiers are in: where they name nothing, the next
    // sources are asked the title.
    if context.pass == Pass::SecondIdentifiers {
        context.pass = Pass::SecondRest;
        if !search::identifiers_answered(&context) {
            let effects = pass::ask_next_title(&context, &mut search);
            if !effects.is_empty() {
                return (
                    IdentifyState::Triangulating {
                        discid,
                        barcode,
                        catalog,
                        isrc,
                        search,
                        context,
                    },
                    effects,
                );
            }
        }
    }

    // The title search goes out now or never.
    let search = if matches!(search, SearchProgress::Pending) {
        let mut effects = Vec::new();
        let started = start_search_progress(&context, &mut effects);
        if !effects.is_empty() {
            return (
                IdentifyState::Triangulating {
                    discid,
                    barcode,
                    catalog,
                    isrc,
                    search: started,
                    context,
                },
                effects,
            );
        }
        started
    } else if !search.is_settled() {
        return (
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, context },
            vec![],
        );
    } else {
        search
    };
    context.record_search(&search);

    // Every lookup is in: go round again while a round brings a new key or
    // an offered row not read yet.
    if matches!(context.documents, DocumentReading::Reading(_)) || !context.pressings_settled() {
        return (
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, context },
            vec![],
        );
    }
    let (mut catalog, effects) = rounds::next_round(&mut context, catalog, &barcode);
    if !effects.is_empty() {
        return (
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, context },
            effects,
        );
    }
    // The first pass has nothing left to ask. Where it found no release on
    // either catalog, the second asks the next sources.
    if context.pass == Pass::First
        && !context.next_sources.is_empty()
        && context.lookup_results().all().next().is_none()
    {
        context.pass = Pass::SecondIdentifiers;
        let effects = pass::ask_next_identifiers(
            &context,
            &mut discid,
            &mut barcode,
            &mut catalog,
            &mut isrc,
        );
        let state =
            IdentifyState::Triangulating { discid, barcode, catalog, isrc, search, context };
        // Where no identifier is to be asked again, the pass goes on to the
        // title at once.
        return if effects.is_empty() { settle_if_ready(state) } else { (state, effects) };
    }
    context.documents = DocumentReading::Read(context.documents.read().to_vec());
    let kept = context.album_links_to_keep();
    let effects = if kept.is_empty() { Vec::new() } else { vec![Effect::KeepAlbumLinks { kept }] };

    // The only place a ledger is recorded; later readers show this one.
    let ledger = context.has_inputs().then(|| {
        run_view(&discid, &barcode, &catalog, &isrc, &search, &context)
            .read_as(&context.lookup_results())
    });

    // Nothing was asked of anyone, so nothing was found wanting.
    if matches!(discid, DiscidProgress::Skipped | DiscidProgress::NotAsked { .. })
        && matches!(barcode, BarcodeProgress::Skipped | BarcodeProgress::NotAsked { .. })
        && matches!(catalog, CatalogProgress::Skipped)
        && matches!(isrc, IsrcProgress::Skipped | IsrcProgress::NotAsked { .. })
        && matches!(search, SearchProgress::Skipped)
    {
        return (
            IdentifyState::ManualOnly { track_count: context.audio.track_count, ledger, context },
            effects,
        );
    }

    (re_derive(context, ledger), effects)
}

/// The recorded results, combined: what the run offers and sets aside.
fn combined(context: &SignalsContext) -> Findings {
    combine_results(context.lookup_results(), &context.text, context.folder_audio())
}

/// Combine the recorded results into `Failed`, `NotFoundAnywhere` or `Found`.
fn re_derive(context: SignalsContext, ledger: Option<IdentifyRunView>) -> IdentifyState {
    // Combine whatever failed: one provider failing leaves the others' matches.
    let findings = combined(&context);
    let track_count = context.audio.track_count;
    let mut failures = context.active_failures();
    failures.extend(context.album_failures(&findings));
    if !failures.is_empty() {
        return IdentifyState::Failed { failures, findings, track_count, ledger, context };
    }
    if findings.is_empty() {
        return IdentifyState::NotFoundAnywhere { ledger, context };
    }
    IdentifyState::Found { findings, track_count, ledger, context }
}

mod context;
mod numbers;
mod pass;
mod pressings;
mod progress;
mod rounds;
mod search;

#[cfg(test)]
pub(crate) use context::SearchedCatalog;
pub use context::SignalsContext;
#[cfg(any(test, feature = "test-utils"))]
pub use context::{BarcodeEvidence, DiscIdEvidence};
use numbers::start_catalog_progress;
#[cfg(test)]
pub(crate) use numbers::CatalogSearch;
pub use numbers::{CatalogLookup, CatalogProgress};
pub use pass::Pass;
pub use pressings::{
    FullRead, FullReadState, PressingAnswer, PressingKey, PressingLookup, PressingState,
};
use progress::{start_barcode_progress, start_discid_progress, start_isrc_progress};
pub use progress::{
    BarcodeProgress, DiscIdAnswer, DiscidProgress, IsrcProgress, LookupResults, LookupState,
    ValueLookup,
};
#[cfg(any(test, feature = "test-utils"))]
pub use progress::{DiscLookup, ProviderLookup};
use search::start_search_progress;
pub use search::{SearchProgress, TitleSearch};

// ── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;

/// `re_derive` for tests in sibling modules; records no ledger.
#[cfg(test)]
pub(crate) fn re_derive_for_tests(context: SignalsContext) -> IdentifyState {
    re_derive(context, None)
}

/// The terminal state these settled pipes land on, ledger and all, for tests
/// in sibling modules. The audio's tags carry no ISRC.
#[cfg(test)]
pub(crate) fn settle_for_tests(
    discid: DiscidProgress,
    barcode: BarcodeProgress,
    catalog: CatalogProgress,
    search: SearchProgress,
    context: SignalsContext,
) -> IdentifyState {
    settle_if_ready(IdentifyState::Triangulating {
        discid,
        barcode,
        catalog,
        isrc: IsrcProgress::Skipped,
        search,
        context,
    })
    .0
}
