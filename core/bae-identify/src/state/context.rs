//! What a run carries forward: the signals it ran against, what the person
//! left out or chose, and every provider's answer, so answers re-combine
//! without re-fetching. A state stood back up from a stored verdict carries an
//! empty one.

use super::lookups::RunLookups;
use super::pressings::{FullRead, FullReadState, PressingLookup};
use super::search::TitleSearch;
use super::{
    BarcodeProgress, CatalogProgress, DiscidProgress, IsrcProgress, MetadataResult, SearchProgress,
    SourceFailure,
};
use crate::agreements::CandidateText;
use crate::combine::{Findings, LookupAnswers};
use crate::documents::{DocumentReading, FullReading, ReleaseReading};
use crate::signals::{
    ArtworkScan, AudioFacts, BarcodeSignal, DiscIdSignal, Signals, SourcedValue, TextSignal,
};
use crate::LookupChoices;
use crate::{IdentifyFailure, NotAskedReason};
use bae_catalogs::album_links::{self, GroupLinks};
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::payloads::DiscIdRelease;
use bae_catalogs::records::{LookupRef, MetadataRef};
use bae_catalogs::servers::AskedServers;
use bae_catalogs::{AudioOrigin, LookupFailure};
use bae_types::text_match::squash;

/// The disc-ID signal and what asking about each of its disc IDs produced.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscIdEvidence {
    pub signal: DiscIdSignal,
    /// Whether the person left the disc IDs out.
    pub excluded: bool,
    /// Each disc ID's lookup results, in the signal's order, once settled.
    pub answers: Vec<Vec<MetadataResult>>,
    /// Why disc IDs could not be looked up, each distinct failure once, which
    /// tells "nothing was learned" from empty `answers`.
    pub failures: Vec<LookupFailure>,
    /// Why nobody was asked about the disc IDs, where nobody was.
    pub not_asked: Option<NotAskedReason>,
    /// The document of each release a lookup answered with, once, as the
    /// answer states it: what the run reads that release from.
    pub documents: Vec<DiscIdRelease>,
}

impl Default for DiscIdEvidence {
    fn default() -> Self {
        Self {
            signal: DiscIdSignal::Absent,
            excluded: false,
            answers: Vec::new(),
            failures: Vec::new(),
            not_asked: None,
            documents: Vec::new(),
        }
    }
}

impl DiscIdEvidence {
    /// Take the input from a new snapshot, keeping the exclusion and results.
    fn refresh_input(&mut self, signal: &DiscIdSignal) {
        self.signal = signal.clone();
    }

    /// Record what the settled pipe found.
    fn record(&mut self, progress: &DiscidProgress) {
        self.answers = progress.answers();
        self.failures = progress.failures();
        self.not_asked = match progress {
            DiscidProgress::NotAsked { reason, .. } => Some(*reason),
            _ => None,
        };
    }

    /// Keep the documents a lookup answered with, each release's once: a
    /// release holding two of the folder's discs is answered for both.
    pub(super) fn hold(&mut self, documents: Vec<DiscIdRelease>) {
        for document in documents {
            if !self.documents.iter().any(|held| held.release() == document.release()) {
                self.documents.push(document);
            }
        }
    }

    /// The document a lookup answered `release` with, where one did.
    pub(super) fn document_of(
        &self,
        release: &bae_catalogs::records::LookupRef,
    ) -> Option<&DiscIdRelease> {
        self.documents.iter().find(|document| document.release() == release)
    }

    /// Every release any disc ID's lookup returned, each once.
    pub fn results(&self) -> Vec<MetadataResult> {
        crate::combine::union_all(&self.answers)
    }

    /// The disc IDs' failures.
    fn active_failures(&self, into: &mut Vec<IdentifyFailure>) {
        into.extend(self.failures.iter().cloned().map(IdentifyFailure::DiscId));
    }
}

/// The candidate's barcodes and what asking every provider about them
/// produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarcodeEvidence {
    /// Every sighting of a barcode in the candidate's files; a code seen twice
    /// is two entries but asked about once.
    pub codes: Vec<SourcedValue>,
    /// Whether there was a barcode source at all, which tells "found none"
    /// from "nothing to read" when `codes` is empty.
    pub had_source: bool,
    /// The codes the person left out of the run.
    pub excluded: Vec<String>,
    /// The lookup's results, once settled.
    pub results: Vec<MetadataResult>,
    /// The providers that failed; others may still have answered.
    pub failures: Vec<SourceFailure>,
    /// Why nobody was asked about any of the codes, where nobody was.
    pub not_asked: Option<NotAskedReason>,
}

impl BarcodeEvidence {
    /// Take the inputs from a new snapshot.
    fn refresh_input(&mut self, signal: &BarcodeSignal) {
        self.codes = signal.codes().to_vec();
        self.had_source = !matches!(signal, BarcodeSignal::Absent);
    }

    /// Record what the settled pipe found.
    fn record(&mut self, progress: &BarcodeProgress) {
        self.results = progress.results();
        self.failures = progress.failures();
        self.not_asked = match progress {
            BarcodeProgress::NotAsked { reason, .. } => Some(*reason),
            _ => None,
        };
    }

    /// The codes the candidate carries, each once, in first-seen order.
    pub fn code_values(&self) -> Vec<String> {
        SourcedValue::values(&self.codes)
    }

    /// Every provider failure.
    fn active_failures(&self, into: &mut Vec<IdentifyFailure>) {
        into.extend(self.failures.iter().cloned().map(IdentifyFailure::Barcode));
    }
}

/// The ISRCs the audio's tags carry and what asking MusicBrainz about them
/// produced; one provider, so one failure.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IsrcEvidence {
    /// Each audio file's ISRC, in the files' order, as the signals carry them.
    pub tagged: Vec<String>,
    /// The lookup's results, once settled.
    pub results: Vec<MetadataResult>,
    /// Why the lookup failed, which tells "nothing was learned" from an empty
    /// `results`.
    pub failure: Option<LookupFailure>,
    /// Why nobody was asked about the codes, where nobody was.
    pub not_asked: Option<NotAskedReason>,
}

impl IsrcEvidence {
    /// Each code once, in first-tagged order: what the lookup asks about.
    pub fn codes(&self) -> Vec<String> {
        let mut codes: Vec<String> = Vec::new();
        for code in &self.tagged {
            if !codes.contains(code) {
                codes.push(code.clone());
            }
        }
        codes
    }

    /// Where most of the audio's recordings were registered — see
    /// [`bae_catalogs::isrc::registered_in`].
    fn registered_in(&self) -> Option<bae_types::pressing::ReleaseArea> {
        bae_catalogs::isrc::registered_in(self.tagged.iter().map(String::as_str))
    }

    /// Record what the settled lookup found.
    fn record(&mut self, progress: &IsrcProgress) {
        self.results = progress.results();
        self.failure = match progress {
            IsrcProgress::Failed { failure } => Some(failure.clone()),
            _ => None,
        };
        self.not_asked = match progress {
            IsrcProgress::NotAsked { reason } => Some(*reason),
            _ => None,
        };
    }

    /// The lookup's failure, where it has one.
    fn active_failures(&self, into: &mut Vec<IdentifyFailure>) {
        if let Some(failure) = &self.failure {
            into.push(IdentifyFailure::Isrc(failure.clone()));
        }
    }
}

/// One catalog number in effect, and what asking every provider about it
/// produced.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchedCatalog {
    pub value: String,
    pub results: Vec<MetadataResult>,
    pub failures: Vec<SourceFailure>,
}

/// The catalog numbers the candidate's text offers, which of them are in
/// effect, and what searching those produced. A number is in effect when the
/// person picked it, or when a release the run found carries it and the
/// folder states it (see `rounds::newly_confirmed`); a number the person
/// struck out is not, however it came.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogEvidence {
    /// The numbers the text offers, each once, in first-seen order.
    pub numbers: Vec<String>,
    /// The numbers the person picked, in the order picked.
    pub chosen: Vec<String>,
    /// The numbers a found release carries that the folder states, as the
    /// release writes them, none picked, in the order found.
    pub confirmed: Vec<String>,
    /// The numbers the person struck out: neither searched nor agreed with.
    pub struck_out: Vec<String>,
    /// What searching each number in effect produced, in the order asked.
    pub searched: Vec<SearchedCatalog>,
}

impl CatalogEvidence {
    /// Take the offered numbers from a new snapshot, dropping a picked number
    /// the list no longer offers — but only once the list is final: not while
    /// text is being read, nor while the run has left the folder's pictures
    /// unread, which may offer it.
    fn refresh_input(&mut self, text: &TextSignal, artwork: &ArtworkScan) {
        self.numbers = text.catalogs().to_vec();
        if matches!(text, TextSignal::Scanning { .. }) || *artwork == ArtworkScan::Unread {
            return;
        }
        let numbers = &self.numbers;
        self.chosen.retain(|chosen| numbers.contains(chosen));
    }

    /// Record what the settled searches found, number by number.
    fn record(&mut self, progress: &CatalogProgress) {
        self.searched = progress
            .lookups()
            .iter()
            .map(|lookup| SearchedCatalog {
                value: lookup.value.clone(),
                results: lookup.results(),
                failures: lookup.failures(),
            })
            .collect();
    }

    /// Whether the person picked `value`.
    pub fn is_chosen(&self, value: &str) -> bool {
        self.chosen.iter().any(|chosen| chosen == value)
    }

    /// Whether the person struck `value` out, however either is spelled.
    pub fn is_struck_out(&self, value: &str) -> bool {
        let key = squash(value);
        self.struck_out.iter().any(|struck| squash(struck) == key)
    }

    /// The numbers in effect: the picked ones not struck out, in the order
    /// picked, then the confirmed ones, in the order found.
    pub fn in_effect(&self) -> Vec<String> {
        self.chosen
            .iter()
            .filter(|value| !self.is_struck_out(value))
            .chain(&self.confirmed)
            .cloned()
            .collect()
    }

    /// Whether `value` is in effect.
    pub fn is_in_effect(&self, value: &str) -> bool {
        self.in_effect().iter().any(|held| held == value)
    }

    /// Whether `value` is one of the numbers picked or confirmed, however
    /// either is spelled.
    pub(crate) fn holds(&self, value: &str) -> bool {
        let key = squash(value);
        self.chosen.iter().chain(&self.confirmed).any(|held| squash(held) == key)
    }

    /// Every searched number's results, in the order asked.
    pub(super) fn active_results(&self) -> Vec<MetadataResult> {
        self.searched.iter().flat_map(|searched| searched.results.iter().cloned()).collect()
    }

    /// Every searched number's provider failures, in the order asked.
    pub(super) fn recorded_failures(&self) -> Vec<SourceFailure> {
        self.searched.iter().flat_map(|searched| searched.failures.iter().cloned()).collect()
    }

    fn active_failures(&self, into: &mut Vec<IdentifyFailure>) {
        into.extend(self.recorded_failures().into_iter().map(IdentifyFailure::Catalog));
    }
}

/// The title the run can search by, and what asking every provider produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchEvidence {
    /// What the draft offered when the run started.
    pub query: Option<TitleSearch>,
    pub results: Vec<MetadataResult>,
    /// The providers that failed; others may still have answered.
    pub failures: Vec<SourceFailure>,
}

impl SearchEvidence {
    fn record(&mut self, progress: &SearchProgress) {
        self.results = progress.results();
        self.failures = progress.failures();
    }

    fn active_failures(&self, into: &mut Vec<IdentifyFailure>) {
        into.extend(self.failures.iter().cloned().map(IdentifyFailure::Search));
    }
}

/// Everything a state needs to re-derive its outcome as answers land, carried
/// through every non-`Idle` state.
#[derive(Clone, Debug, PartialEq)]
pub struct SignalsContext {
    /// The catalogs this run asks, fixed when it starts.
    pub providers: Vec<LookupCatalog>,
    /// The server each catalog is asked at, fixed when it starts.
    pub servers: AskedServers,
    /// The person's lookup choices as the run started with them.
    pub choices: LookupChoices,
    /// Where the artwork pass has got to, from the latest snapshot.
    pub artwork: ArtworkScan,
    /// What the candidate's files say about where its audio came from.
    pub origin: AudioOrigin,
    /// The audio being identified, read off its files.
    pub audio: AudioFacts,
    pub disc: DiscIdEvidence,
    pub barcode: BarcodeEvidence,
    pub catalog: CatalogEvidence,
    pub isrc: IsrcEvidence,
    /// Each track's title as the folder gives it, from the latest snapshot.
    pub track_titles: Vec<String>,
    pub search: SearchEvidence,
    /// The candidate's own text, normalized — what a result is judged against.
    pub text: CandidateText,
    /// Whether `text` is final; a run does not settle before it is.
    pub text_settled: bool,
    /// The full documents of the rows the run offers, read once every
    /// lookup has settled.
    pub documents: DocumentReading,
    /// The offered rows' pressings, each looked up on a catalog its row had
    /// no record of.
    pub pressings: Vec<PressingLookup>,
    /// The Discogs releases read in full for rows with no MusicBrainz record.
    pub full_reads: Vec<FullRead>,
    /// What the run asked and got, recorded as it settles.
    pub lookups: RunLookups,
}

impl Default for SignalsContext {
    /// Nothing read, nobody asked.
    fn default() -> Self {
        Self {
            providers: Vec::new(),
            servers: AskedServers::default(),
            choices: LookupChoices::default(),
            artwork: ArtworkScan::Absent,
            origin: AudioOrigin::default(),
            audio: AudioFacts::default(),
            disc: DiscIdEvidence::default(),
            barcode: BarcodeEvidence::default(),
            catalog: CatalogEvidence::default(),
            isrc: IsrcEvidence::default(),
            track_titles: Vec::new(),
            search: SearchEvidence::default(),
            text: CandidateText::default(),
            text_settled: false,
            documents: DocumentReading::Pending,
            pressings: Vec::new(),
            full_reads: Vec::new(),
            lookups: RunLookups::default(),
        }
    }
}

impl SignalsContext {
    /// The audio an offered release's document is read against: its tracks'
    /// lengths, where its files say it came from, and its Disc IDs. `None`
    /// before the audio is measured.
    pub(crate) fn read_audio(&self) -> Option<bae_catalogs::reading::ReadAudio> {
        Some(bae_catalogs::reading::ReadAudio::new(
            bae_catalogs::reading::MeasuredLengths::new(self.audio.track_lengths_ms.clone())?,
            self.origin.clone(),
            self.disc.signal.disc_ids(),
        ))
    }

    /// What the folder's files say about its audio, as combine reads it.
    pub(crate) fn folder_audio(&self) -> crate::medium::FolderAudio<'_> {
        crate::medium::FolderAudio {
            origin: &self.origin,
            mono: self.audio.mono,
            track_count: self.audio.track_count,
            track_titles: &self.track_titles,
            registered_in: self.isrc.registered_in(),
        }
    }

    /// The context a run starts with, before its first snapshot.
    pub(super) fn started(
        servers: AskedServers,
        choices: LookupChoices,
        title_search: Option<TitleSearch>,
    ) -> Self {
        Self {
            providers: servers.catalogs(),
            servers,
            choices: choices.clone(),
            search: SearchEvidence { query: title_search, ..Default::default() },
            disc: DiscIdEvidence { excluded: choices.disc_id_excluded, ..Default::default() },
            barcode: BarcodeEvidence { excluded: choices.excluded_barcodes, ..Default::default() },
            catalog: CatalogEvidence {
                chosen: choices.chosen_catalogs,
                struck_out: choices.discounted_catalogs,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// Take the inputs from a new snapshot, keeping choices and results.
    pub(super) fn refresh_inputs(
        &mut self,
        signals: &Signals,
        audio: AudioFacts,
        artwork: ArtworkScan,
    ) {
        self.artwork = artwork;
        self.origin = signals.origin.clone();
        self.isrc.tagged = signals.isrcs.clone();
        self.track_titles = signals.track_titles.clone();
        self.audio = audio;
        self.disc.refresh_input(&signals.disc_id);
        self.barcode.refresh_input(&signals.barcode);
        self.catalog.refresh_input(&signals.text, &self.artwork);
        self.text = CandidateText::of(
            &signals.text_pool,
            &self.catalog.struck_out,
            signals.barcode.codes(),
        );
        self.text_settled = !matches!(signals.text, TextSignal::Scanning { .. });
    }

    pub(super) fn record_results(
        &mut self,
        discid: &DiscidProgress,
        barcode: &BarcodeProgress,
        catalog: &CatalogProgress,
        isrc: &IsrcProgress,
    ) {
        self.disc.record(discid);
        self.barcode.record(barcode);
        self.catalog.record(catalog);
        self.isrc.record(isrc);
    }

    /// Record what the title search found; it settles after the identifiers.
    pub(super) fn record_search(&mut self, search: &SearchProgress) {
        self.search.record(search);
    }

    /// Every key's results with their documents applied, and what each
    /// MusicBrainz album on the list was read to be, in the order combine
    /// takes them.
    pub(super) fn lookup_results(&self) -> LookupAnswers {
        let read = |results: Vec<MetadataResult>| -> Vec<_> {
            results
                .into_iter()
                .map(|mut result| {
                    self.documents.apply(&mut result);
                    result
                })
                .collect()
        };
        let mut answers = LookupAnswers {
            disc_id: self.disc.answers.iter().cloned().map(read).collect(),
            barcode: read(self.barcode.results.clone()),
            catalog: read(self.catalog.active_results()),
            isrc: read(self.isrc.results.clone()),
            search: read(self.search.results.clone()),
            pressing: read(self.pressings.iter().flat_map(PressingLookup::results).collect()),
        };
        let groups = self.album_groups(&answers);
        for result in answers
            .disc_id
            .iter_mut()
            .chain([
                &mut answers.barcode,
                &mut answers.catalog,
                &mut answers.isrc,
                &mut answers.search,
                &mut answers.pressing,
            ])
            .flatten()
        {
            album_links::apply(result, &groups);
        }
        answers
    }

    /// What each MusicBrainz album on the list was read to be, from the
    /// documents read so far.
    fn album_groups(&self, answers: &LookupAnswers) -> Vec<GroupLinks> {
        let list: Vec<&MetadataResult> = answers.all().collect();
        album_links::read_groups(&list, |release| {
            self.documents.album_statements(&bae_catalogs::records::LookupRef::new(
                LookupCatalog::MusicBrainz,
                release,
            ))
        })
    }

    /// What the run's MusicBrainz albums were read to be, to keep beyond it
    /// (see [`album_links::to_keep`]).
    pub(super) fn album_links_to_keep(&self) -> Vec<(String, Vec<MetadataRef>)> {
        let answers = self.lookup_results();
        let list: Vec<&MetadataResult> = answers.all().collect();
        album_links::to_keep(&self.album_groups(&answers), &list)
    }

    /// Whether every offered row's pressing lookup, and every read in full
    /// one waits for, has answered.
    pub(super) fn pressings_settled(&self) -> bool {
        self.pressings.iter().all(PressingLookup::is_settled)
            && self.full_reads.iter().all(|read| read.state != FullReadState::Reading)
    }

    /// Land the read in full of `release`, where one is waited for: its
    /// reading takes the place of the run's earlier one, and Discogs failing
    /// to give the release keeps that one.
    pub(super) fn answer_full_read(
        &mut self,
        release: LookupRef,
        outcome: Result<Box<FullReading>, LookupFailure>,
    ) {
        let Some(read) = self
            .full_reads
            .iter_mut()
            .find(|read| read.release == release && read.state == FullReadState::Reading)
        else {
            return;
        };
        let failed = |source, failure| FullReadState::Failed(SourceFailure { source, failure });
        read.state = match outcome {
            Ok(full) => {
                let FullReading { document, musicbrainz_failure } = *full;
                self.documents.replace(ReleaseReading { release, document: Ok(document) });
                match musicbrainz_failure {
                    Some(failure) => failed(Catalog::MusicBrainz, failure),
                    None => FullReadState::Read,
                }
            }
            Err(failure) => failed(Catalog::Discogs, failure),
        };
    }

    /// Why the album of a release `findings` would have the run pick is not
    /// known: its read could not get a page its catalog's album statements
    /// need. An import joins an album of the library by the links the run
    /// stores, so a run with one of these picks nothing.
    pub(super) fn album_failures(&self, findings: &Findings) -> Vec<IdentifyFailure> {
        let Ok(pick) = crate::fit::unattended_pick(
            &findings.matches,
            &findings.pressings,
            findings.medium_conflict,
            self.audio.track_count,
        ) else {
            return Vec::new();
        };
        let (primary, partners) = pick.pressing().claims();
        std::iter::once(primary)
            .chain(partners)
            .filter_map(|release| self.documents.album_failure(&release))
            .map(IdentifyFailure::Album)
            .collect()
    }

    pub(super) fn active_failures(&self) -> Vec<IdentifyFailure> {
        let mut failures = Vec::new();
        self.disc.active_failures(&mut failures);
        self.barcode.active_failures(&mut failures);
        self.catalog.active_failures(&mut failures);
        self.isrc.active_failures(&mut failures);
        self.search.active_failures(&mut failures);
        failures.extend(
            self.full_reads
                .iter()
                .filter_map(|read| match &read.state {
                    FullReadState::Failed(failure) => Some(failure.clone()),
                    FullReadState::Reading | FullReadState::Read => None,
                })
                .chain(self.pressings.iter().filter_map(PressingLookup::failure))
                .map(IdentifyFailure::Pressing),
        );
        failures
    }

    /// Whether extraction gave this run anything to lay out: a disc ID, a
    /// barcode source, a catalog number, or an ISRC.
    pub fn has_inputs(&self) -> bool {
        !matches!(self.disc.signal, DiscIdSignal::Absent)
            || self.barcode.had_source
            || !self.barcode.codes.is_empty()
            || !self.catalog.numbers.is_empty()
            || !self.isrc.tagged.is_empty()
    }
}

#[cfg(test)]
#[path = "context_tests.rs"]
mod tests;
