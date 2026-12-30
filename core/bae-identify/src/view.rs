//! This module holds the identify state that every surface draws: the album
//! cards of a run or a verdict with their badges, read from the rows the
//! verdict write stored ([`VerdictCards`]), and the run's ledger
//! ([`IdentifyRunView`]), one row per value and one cell per provider. The
//! bridge and automation copy it field by field.
//!
//! The ledger is recorded once as a run ends, each release in its cells as
//! the run last read it, and stored with its verdict.

use super::agreements::{judged_results, Agreements, CandidateText};
use super::combine::{Findings, LookupAnswers};
use super::row_facts::FolderFacts;
use super::state::{
    BarcodeProgress, CatalogLookup, CatalogProgress, DiscidProgress, IsrcProgress, LookupResults,
    LookupState, SearchProgress, SignalsContext, ValueLookup,
};
use super::NotAskedReason;
use crate::release_group::{group_formed_rows, group_results, ReleaseGroup, Statement};
use crate::signals::{ArtworkImageNumber, ArtworkScan, DiscIdSignal};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::search::MetadataResult;
use bae_catalogs::search::SourceFailure;
use bae_catalogs::LookupFailure;

/// The cards a ledger cell that found releases carries: the album cards the
/// releases fold into ([`Vec<ReleaseGroup>`], what the verdict write and the
/// agreement check read), or [`NoCards`] for a ledger read for a screen, whose
/// cells say how many pressings they found and no more. The state that holds
/// the ledger carries its own cards the same way.
pub trait CellCards: Clone + std::fmt::Debug + PartialEq {
    /// The cards a state carries beside its ledger.
    type Cards: Clone + std::fmt::Debug + PartialEq;

    /// `cards` as a state of this ledger carries them.
    fn state_cards(cards: MatchCards) -> Self::Cards;
}

impl CellCards for Vec<ReleaseGroup> {
    type Cards = MatchCards;

    fn state_cards(cards: MatchCards) -> MatchCards {
        cards
    }
}

impl CellCards for NoCards {
    type Cards = NoCards;

    fn state_cards(_cards: MatchCards) -> NoCards {
        NoCards
    }
}

/// The cards of a ledger cell that a read left out. A cell with these says how
/// many pressings it found and holds no release.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoCards;

/// One provider's lookup of one value: a cell of the ledger.
#[derive(Debug, Clone, PartialEq)]
pub enum LookupView<C: CellCards = Vec<ReleaseGroup>> {
    /// Not asked yet: the codes are still being read off the artwork.
    Queued,
    NotAsked {
        reason: NotAskedReason,
    },
    LookingUp,
    /// How many pressings the lookup named, and the album cards they fold
    /// into.
    Found {
        count: u32,
        /// The cards themselves, or [`NoCards`] where the read left them out.
        groups: C,
    },
    NoMatch,
    Failed {
        failure: LookupFailure,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProviderCell<C: CellCards = Vec<ReleaseGroup>> {
    pub source: LookupCatalog,
    pub lookup: LookupView<C>,
}

/// One value extraction found, as a row of the ledger.
#[derive(Debug, Clone, PartialEq)]
pub struct SignalValueRow<C: CellCards = Vec<ReleaseGroup>> {
    pub value: String,
    /// Whether the person left the value out: a barcode they unchecked, a
    /// catalog number they struck out.
    pub excluded: bool,
    /// One per provider in the run, in the run's provider order.
    pub cells: Vec<ProviderCell<C>>,
}

/// The disc IDs, read off the LOGs and CUEs and each looked up on
/// [`LookupCatalog::DISC_ID`] alone, so each has one lookup and no cells.
#[derive(Debug, Clone, PartialEq)]
pub enum DiscIdStepView<C: CellCards = Vec<ReleaseGroup>> {
    /// Extraction has not reported yet.
    Reading,
    /// No LOG or CUE to read one off.
    Absent,
    /// The CUE lays out audio at a sample rate no CD has, so it was not read.
    NotCdAudio,
    /// One row per disc ID, in the order they were read.
    Read { discs: Vec<DiscIdRow<C>> },
}

/// One disc ID and its lookup.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscIdRow<C: CellCards = Vec<ReleaseGroup>> {
    pub disc_id: String,
    pub lookup: LookupView<C>,
}

/// The barcodes, read off the artwork and the CUE sheets, each asked of every
/// provider.
#[derive(Debug, Clone, PartialEq)]
pub enum BarcodeStepView<C: CellCards = Vec<ReleaseGroup>> {
    /// No barcode source at all.
    Absent,
    /// There was a source and it held no code.
    NoCodes,
    /// One row per code, in the order first seen. While `scanning`, more rows
    /// may come and every cell is queued.
    Rows { scanning: bool, rows: Vec<SignalValueRow<C>> },
}

/// A catalog number the folder's text offers that is not in effect: neither
/// picked, nor carried by a release the run found, nor struck out. A surface
/// folds these behind their count, for the person to pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogCandidateView {
    pub value: String,
}

/// The catalog numbers: the ones in effect, each searched on every catalog,
/// and the rest offered.
#[derive(Debug, Clone, PartialEq)]
pub enum CatalogStepView<C: CellCards = Vec<ReleaseGroup>> {
    /// Extraction found no catalog number to offer, none is in effect, and
    /// extraction is not still looking.
    NoneFound,
    Numbers {
        /// Whether the artwork is still being read, so more numbers may come.
        scanning: bool,
        /// The numbers in effect — the picked ones in the order picked, then
        /// the ones a found release carries that the folder states, in the
        /// order found — each with its search; then the numbers the person
        /// struck out, left out and asked of nobody.
        rows: Vec<SignalValueRow<C>>,
        /// The numbers the text offers that are none of those.
        candidates: Vec<CatalogCandidateView>,
        /// How many `candidates` there are.
        candidate_count: u32,
    },
}

/// The ISRCs the audio's tags carry, looked up together on
/// [`LookupCatalog::ISRC`] alone, so the step has one lookup and no cells.
#[derive(Debug, Clone, PartialEq)]
pub enum IsrcStepView<C: CellCards = Vec<ReleaseGroup>> {
    /// Extraction has not reported yet.
    Reading,
    /// No audio file's tags carry one.
    Absent,
    /// At least one code is carried.
    Read {
        /// The code a surface shows: the first, in the files' order.
        shown: String,
        /// How many codes there are besides `shown`.
        more_count: u32,
        /// Every code, each once, in the files' order.
        isrcs: Vec<String>,
        lookup: LookupView<C>,
    },
}

/// The title search, asked of every provider when the identifiers name
/// nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchStepView<C: CellCards = Vec<ReleaseGroup>> {
    /// No search goes out: the identifiers answered, or the draft has no
    /// title to search by.
    NotNeeded,
    /// The identifiers are still being looked up.
    Waiting { album: String, artist: String },
    Searched {
        album: String,
        /// Blank where the draft names no album artist.
        artist: String,
        cells: Vec<ProviderCell<C>>,
    },
}

/// The run as a ledger: the three identifiers, the ISRCs and the title
/// search.
#[derive(Debug, Clone, PartialEq)]
pub struct IdentifyRunView<C: CellCards = Vec<ReleaseGroup>> {
    /// The providers the run asks, in cell order.
    pub providers: Vec<LookupCatalog>,
    pub disc_id: DiscIdStepView<C>,
    pub barcode: BarcodeStepView<C>,
    pub catalog: CatalogStepView<C>,
    pub isrc: IsrcStepView<C>,
    pub search: SearchStepView<C>,
    /// The image of the artwork being read, while a run reads one: a step
    /// still scanning has none before the pass reports its first image.
    pub artwork_image: Option<ArtworkImageNumber>,
}

impl<C: CellCards> IdentifyRunView<C> {
    /// Whether the artwork is still being read, so more barcodes or catalog
    /// numbers may come.
    pub fn reading_artwork(&self) -> bool {
        matches!(self.barcode, BarcodeStepView::Rows { scanning: true, .. })
            || matches!(self.catalog, CatalogStepView::Numbers { scanning: true, .. })
    }
}

/// One candidate's identify state as a surface renders it. A settled state
/// carries the ledger its run recorded, or none when there was nothing to lay
/// out.
///
/// Its `cards` hold every card the answers make, the rows agreement set aside
/// on their album's card beside the offered ones: the cards that offer a row
/// first, then the cards whose every row the agreement check set aside.
/// `narrowed_out_count` is how many rows the agreement check set aside across
/// every card, which a surface's "more" disclosure counts.
#[derive(Debug, Clone, PartialEq)]
pub enum IdentifyStateView<C: CellCards = Vec<ReleaseGroup>> {
    Idle,

    /// Lookups in flight, with what the answers so far combine to.
    Triangulating {
        run: IdentifyRunView<C>,
        cards: C::Cards,
        narrowed_out_count: u32,
    },

    /// The matches, one card per release group.
    Found {
        run: Option<IdentifyRunView<C>>,
        cards: C::Cards,
        track_count: u32,
        narrowed_out_count: u32,
        /// Whether the verdict picks a release on its own, which the step
        /// that ends the run reads in full, or why it picks none.
        decision: FoundDecision,
        /// Whether the offered rows are several pressings of one album,
        /// which the folder can be linked to with its pressing unknown.
        offers_shared_album: bool,
        /// Why the cover of the pressing the verdict picked could not be
        /// fetched, which a surface says under the matches with a retry of
        /// that fetch. `None` when nothing failed.
        cover_failure: Option<CoverFailure>,
    },

    NotFoundAnywhere {
        run: Option<IdentifyRunView<C>>,
    },

    /// Nothing was looked up, so a surface offers manual search.
    ManualOnly {
        track_count: u32,
        run: Option<IdentifyRunView<C>>,
    },

    /// bae broke on its own side and the run ended there, with why.
    Error {
        failure: bae_catalogs::InternalFailure,
    },

    /// A lookup failed, with whatever the lookups that answered combine to.
    Failed {
        run: Option<IdentifyRunView<C>>,
        /// The failures no cell of `run` shows, for a surface to say in lines
        /// of their own: those of the lookups the ledger has no cell for — an
        /// offered row's pressing, the fetches applying the release the run
        /// picked — and, with no ledger, every one. A failure a cell shows is
        /// said there, beside its retry — see `IdentifyRunView::shows`.
        /// `None` when a cell shows every failure.
        failure_lines: Option<FailureLines>,
        cards: C::Cards,
        narrowed_out_count: u32,
        /// Whether the offered rows are several pressings of one album, as
        /// for `Found`.
        offers_shared_album: bool,
    },
}

/// Why the cover of the pressing a found verdict picked could not be fetched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverFailure {
    /// The catalog did not answer, which a surface says as it says a failed
    /// lookup.
    Lookup(SourceFailure),
    /// Any other failure: an answer that is no usable image, or bae's own.
    Other(bae_diagnostics::UiError),
}

/// What the folder's text agrees with about one row: its badges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowAgreements {
    /// The fields of its pressing the text states.
    pub fields: Agreements,
    /// The note of each of its records the ranking's notes point went to it
    /// for — see [`Findings::named_notes`] — each naming its catalog where
    /// the notes differ. Absent where the points went to it for no note, as
    /// for a row set aside: the row then has no note line.
    pub notes: Option<Vec<Statement<String>>>,
}

/// The album cards of a verdict or a run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchCards {
    /// The cards that offer a row first, then the cards whose every row the
    /// agreement check set aside.
    pub groups: Vec<ReleaseGroup>,
}

/// The album cards of a verdict or a run that is still running, and what a
/// surface shows beside them, as the verdict's rows stored them: the rows
/// that the agreement check set aside on their album's card beside the
/// offered ones, and
/// the counts the "more" disclosure and the album link read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VerdictCards {
    pub cards: MatchCards,
    /// How many rows the agreement check set aside, across every card.
    pub narrowed_out_count: u32,
    /// Whether the offered rows are several pressings of one album.
    pub offers_shared_album: bool,
    /// What a found verdict decides; `None` for every other shape.
    pub decision: Option<FoundDecision>,
    /// The failures of a failed verdict that no cell of its ledger shows,
    /// which a surface says in lines of their own beneath it. `None` when a
    /// cell shows every failure, and for every other shape.
    pub failure_lines: Option<FailureLines>,
}

/// The failures of a failed verdict that no cell of its ledger shows: each of
/// them, and the blocks of lines a screen draws them in. A page that offers
/// no releases names each catalog; a page that offers releases names the
/// catalogs that failed the fetches of the release the run picked, and each
/// lookup whose results the list is missing.
#[derive(Debug, Clone, PartialEq)]
pub struct FailureLines {
    /// Every one, in the order the run met them. The list holds at least one
    /// failure.
    pub all: Vec<super::IdentifyFailure>,
    /// Each catalog among them, once for each way it failed, in the order the
    /// run first met it.
    pub catalogs: Vec<SourceFailure>,
    /// The same for the failed fetches of the release the run picked: a page
    /// saying which album it is. They leave no results missing from the list,
    /// and they are why the run did not apply its pick. `None` when no fetch
    /// of the picked release failed.
    pub pick_catalogs: Option<Vec<SourceFailure>>,
    /// Each lookup among the other failures, once, in the order the run first
    /// met it.
    pub missing_searches: Vec<MissingSearch>,
}

/// A lookup that failed, so a list of the releases a run offers is missing
/// its results: which step of identification asked it, and which catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MissingSearch {
    pub step: LookupStep,
    pub catalog: bae_catalogs::catalog::Catalog,
}

/// A step of identification that asks a catalog: an identifier the folder
/// carries, the title search the run fell back on, or the lookup of an
/// offered row's pressing on a catalog that has no record of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LookupStep {
    DiscId,
    Barcode,
    Catalog,
    Isrc,
    TitleSearch,
    Pressing,
}

/// What a found verdict decides about its releases, as the verdict's write
/// stored it by [`super::unattended_pick`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoundDecision {
    /// The verdict picks the release this names on its own, without asking
    /// the person: the lead of its one pressing.
    Picks(String),
    /// The verdict picks none of its releases, with the check against the
    /// folder the found release failed when that check is why.
    Declined(Option<super::FolderCheck>),
}

impl FoundDecision {
    /// The check against the folder the found release failed, when that is
    /// why the verdict picks none.
    pub fn folder_check(&self) -> Option<&super::FolderCheck> {
        match self {
            Self::Picks(_) => None,
            Self::Declined(check) => check.as_ref(),
        }
    }

    /// The release the verdict picks on its own; `None` when it picks none.
    pub fn pick(&self) -> Option<&str> {
        match self {
            Self::Picks(lead) => Some(lead),
            Self::Declined(_) => None,
        }
    }
}

/// A verdict's releases judged against the folder's text, and the album
/// cards they fold into.
pub struct JudgedFindings {
    /// Every card the releases make. A card holds its album's offered rows
    /// and the rows the agreement check set aside.
    pub groups: Vec<ReleaseGroup>,
    /// What the folder's text agrees with about each release, aligned with
    /// [`Findings::releases`]: the offered releases, then the set-aside ones.
    pub agreements: Vec<Agreements>,
}

impl JudgedFindings {
    /// Judge `findings` against `text` and fold them into cards. `ledger` is
    /// the run's, whose disc-ID lookups say which releases agree on a disc ID;
    /// `None` when the run made no Disc ID lookups. The folder check states
    /// the medium conflict; this function does not.
    pub fn of(
        findings: &Findings,
        ledger: Option<&IdentifyRunView>,
        text: &CandidateText,
        track_count: u32,
    ) -> Self {
        let facts = FolderFacts::of(text, findings.releases());
        let by_disc_id = ledger.map(IdentifyRunView::disc_id_releases).unwrap_or_default();
        let offered = judged_results(findings.matches.clone(), &by_disc_id, text, &facts);
        let set_aside =
            judged_results(findings.narrowed_out.matches.clone(), &by_disc_id, text, &facts);
        let agreements = offered.iter().chain(&set_aside).map(|(_, agreed)| *agreed).collect();
        let groups = group_formed_rows(
            offered,
            &findings.pressings,
            set_aside,
            &findings.narrowed_out.pressings,
            Some(track_count),
        );
        Self { groups, agreements }
    }
}

mod chip;
mod ledger;
mod outcome;
pub use chip::{ChipLook, ChipState, ChipTrailing, IdentifierKind};
use ledger::{
    barcode_step, catalog_step, disc_id_step, identifiers_found_something, isrc_step, search_step,
};
pub use outcome::{PublishedRun, RunOutcome};

/// The run as it stands, laid out as its ledger.
pub(super) fn run_view(
    discid: &DiscidProgress,
    barcode: &BarcodeProgress,
    catalog: &CatalogProgress,
    isrc: &IsrcProgress,
    search: &SearchProgress,
    context: &SignalsContext,
) -> IdentifyRunView {
    let scanning = matches!(context.artwork, ArtworkScan::Reading { .. });
    IdentifyRunView {
        providers: context.providers.clone(),
        disc_id: disc_id_step(discid, context),
        barcode: barcode_step(barcode, context, scanning),
        catalog: catalog_step(catalog, context, scanning),
        isrc: isrc_step(isrc, context),
        search: search_step(search, identifiers_found_something(discid, barcode, catalog), context),
        artwork_image: context.artwork.reading_image(),
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
