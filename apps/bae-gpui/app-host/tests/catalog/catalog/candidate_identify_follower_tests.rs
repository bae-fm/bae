//! A pane shows a key's five values together, and its search's calls are those of the candidate
//! on screen.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    BridgeCandidateCards, BridgeCandidateRuntimeSnapshot, BridgeError, BridgeIdentifyState,
    BridgeLookupCatalog, BridgeLookupFailure, BridgeSearchCards, BridgeSearchHead,
    BridgeSearchQuery, BridgeSearchSources, BridgeShownIdentifyState, BridgeSignals,
    BridgeSourceSearch, BridgeSourceSearchEntry, BridgeTextSignal,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeCandidateSearch, FakeImporter, OwedAnswers, RecordedCall};
use bae_gpui_release_editing::{
    CandidateRuntimeReader, DrawnCandidate, HeldValue, IdentifySubject, SearchCall,
};
use gpui::TestAppContext;

type Reader = CandidateRuntimeReader<&'static str>;

const KEY_A: &[u8] = &[1];
const KEY_B: &[u8] = &[2];
const KEY_C: &[u8] = &[3];

struct Pane {
    line: OwedAnswers,
    reads: Rc<FakeCandidateSearch>,
    reader: Reader,
}

impl Pane {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let reads = Rc::new(FakeCandidateSearch::new(line.clone()));
        let reader = cx.update(|cx| {
            Reader::new(
                reads.clone(),
                UnansweredCount::default(),
                |error| panic!("a read's end failed: {error}"),
                cx,
            )
        });
        Self { line, reads, reader }
    }

    fn show(&mut self, key: &[u8], candidate: &'static str, cx: &mut TestAppContext) {
        cx.update(|cx| self.reader.show(Some((key.to_vec(), candidate)), cx));
    }

    fn drawn(&mut self, cx: &mut TestAppContext) -> Option<DrawnCandidate<&'static str>> {
        cx.update(|cx| self.reader.drawn(cx))
    }

    /// The candidate drawn and the track count of the values beside it.
    fn drawn_count(&mut self, cx: &mut TestAppContext) -> (&'static str, Option<u32>) {
        let drawn = self.drawn(cx).expect("a candidate is shown");
        let runtime = drawn.shown.and_then(|shown| shown.read.runtime.ok());
        let count = runtime.and_then(|runtime| match runtime.identify_state {
            BridgeShownIdentifyState::State {
                state: BridgeIdentifyState::ManualOnly { track_count, .. },
            } => Some(track_count),
            _ => None,
        });
        (drawn.candidate, count)
    }

    fn hand_on(&self, cx: &mut TestAppContext) {
        cx.run_until_parked();
        assert!(self.line.hand_on_next());
        cx.run_until_parked();
    }

    fn runtime(&self, state: BridgeIdentifyState, cx: &mut TestAppContext) {
        self.reads.owe_runtime(BridgeCandidateRuntimeSnapshot {
            identify_state: BridgeShownIdentifyState::State { state },
            has_groups: false,
            musicbrainz_busy: false,
        });
        self.hand_on(cx);
    }

    fn manual(&self, track_count: u32, cx: &mut TestAppContext) {
        self.runtime(BridgeIdentifyState::ManualOnly { track_count, run: None }, cx);
    }

    fn cards(&self, cx: &mut TestAppContext) {
        self.reads.owe_cards(BridgeCandidateCards { groups: Vec::new() });
        self.hand_on(cx);
    }

    fn search_head(&self, cx: &mut TestAppContext) {
        self.reads.owe_search_head(BridgeSearchHead {
            typed: None,
            signals: None,
            artwork_image: None,
        });
        self.hand_on(cx);
    }

    fn search_sources(&self, sources: Vec<BridgeSourceSearchEntry>, cx: &mut TestAppContext) {
        self.reads.owe_search_sources(BridgeSearchSources { sources });
        self.hand_on(cx);
    }

    fn search_cards(&self, cx: &mut TestAppContext) {
        self.reads.owe_search_cards(BridgeSearchCards { groups: Vec::new() });
        self.hand_on(cx);
    }

    /// A key's three search reads answer: it holds no typed search.
    fn no_search(&self, cx: &mut TestAppContext) {
        self.search_head(cx);
        self.search_sources(Vec::new(), cx);
        self.search_cards(cx);
    }

    fn send(&self, key: &[u8], call: SearchCall, cx: &mut TestAppContext) {
        let importer = FakeImporter::new(self.line.clone());
        cx.update(|cx| {
            self.reader.send(
                key,
                IdentifySubject::Folder,
                call,
                importer,
                |error, _| panic!("the call failed: {error}"),
                cx,
            )
        });
        cx.run_until_parked();
    }

    fn calls(&self, name: &str) -> Vec<RecordedCall> {
        self.line.calls_of(name)
    }
}

/// A pane on a key whose reads have all answered.
fn shown_pane(cx: &mut TestAppContext) -> Pane {
    let mut pane = Pane::new(cx);
    pane.show(KEY_A, "a", cx);
    pane.runtime(BridgeIdentifyState::Idle, cx);
    pane.cards(cx);
    pane.no_search(cx);
    pane
}

fn words() -> BridgeSearchQuery {
    BridgeSearchQuery::General { artist: "Pale Meridian".into(), album: "Low Tide".into() }
}

#[gpui::test]
fn a_key_shows_once_all_reads_answered(cx: &mut TestAppContext) {
    let mut pane = Pane::new(cx);
    pane.show(KEY_A, "a", cx);
    pane.runtime(BridgeIdentifyState::Idle, cx);
    pane.cards(cx);
    pane.search_head(cx);
    pane.search_sources(Vec::new(), cx);
    assert!(pane.drawn(cx).unwrap().shown.is_none());
    pane.search_cards(cx);
    assert_eq!(pane.drawn(cx).unwrap().shown.unwrap().key, KEY_A);
}

#[gpui::test]
fn a_new_key_shows_once_all_its_reads_answered(cx: &mut TestAppContext) {
    let mut pane = shown_pane(cx);
    assert_eq!(pane.drawn_count(cx), ("a", None));

    pane.show(KEY_B, "b", cx);
    pane.search_cards(cx);
    pane.manual(5, cx);
    pane.search_head(cx);
    assert_eq!(pane.drawn_count(cx), ("a", None));

    pane.show(KEY_C, "c", cx);
    pane.search_sources(Vec::new(), cx);
    pane.manual(7, cx);
    pane.search_cards(cx);
    pane.cards(cx);
    assert_eq!(pane.drawn_count(cx), ("a", None));
    pane.search_head(cx);
    assert_eq!(pane.drawn_count(cx), ("c", Some(7)));
    assert_eq!(pane.drawn(cx).unwrap().shown.unwrap().key, KEY_C);

    pane.manual(8, cx);
    assert_eq!(pane.drawn_count(cx), ("c", Some(8)));
}

#[test]
fn a_candidate_whose_reads_are_out_is_drawn_as_the_previous_one() {
    let mut held = HeldValue::default();

    let first = held.drawn("a", KEY_A, None);
    assert_eq!(first.1, "a", "nothing was shown before: draw the own");

    let settled = held.drawn("a2", KEY_A, Some(KEY_A));
    assert_eq!(settled.1, "a2");

    let waiting = held.drawn("b", KEY_B, Some(KEY_A));
    assert_eq!(waiting, (KEY_A.to_vec(), "a2"), "the previous candidate stays");

    let answered = held.drawn("b", KEY_B, Some(KEY_B));
    assert_eq!(answered, (KEY_B.to_vec(), "b"));
}

#[gpui::test]
fn clearing_the_selection_clears_the_values(cx: &mut TestAppContext) {
    let mut pane = shown_pane(cx);
    cx.update(|cx| pane.reader.show(None, cx));
    assert!(pane.drawn(cx).is_none());
    pane.show(KEY_A, "a", cx);
    assert!(pane.drawn(cx).unwrap().shown.is_none());
}

#[gpui::test]
fn a_key_shows_with_a_failed_read(cx: &mut TestAppContext) {
    let mut pane = shown_pane(cx);
    pane.show(KEY_B, "b", cx);
    cx.run_until_parked();
    let failure = BridgeError::internal("the cards could not be read");
    pane.reads.fail_cards(failure.clone());
    pane.hand_on(cx);
    pane.manual(5, cx);
    pane.no_search(cx);

    assert_eq!(pane.drawn_count(cx), ("b", Some(5)));
    let read = pane.drawn(cx).unwrap().shown.unwrap().read;
    assert_eq!(read.cards.unwrap_err(), failure);

    pane.manual(6, cx);
    assert_eq!(pane.drawn_count(cx), ("b", Some(6)), "the other reads stay live");
}

/// The form's clues come from the head's read, so a failure of another search read leaves them.
#[gpui::test]
fn the_heads_clues_stay_when_another_search_read_fails(cx: &mut TestAppContext) {
    let mut pane = Pane::new(cx);
    pane.show(KEY_A, "a", cx);
    pane.runtime(BridgeIdentifyState::Idle, cx);
    pane.cards(cx);
    let text =
        BridgeTextSignal::Scanning { catalogs: Vec::new(), free_text: vec!["Low Tide".into()] };
    let signals = BridgeSignals { text: text.clone() };
    pane.reads.owe_search_head(BridgeSearchHead {
        typed: None,
        signals: Some(signals),
        artwork_image: None,
    });
    pane.hand_on(cx);
    pane.reads.fail_search_sources(BridgeError::internal("the sources could not be read"));
    pane.hand_on(cx);
    pane.search_cards(cx);

    let search = pane.drawn(cx).unwrap().shown.unwrap().read.search;
    assert!(search.sources.is_err());
    let clues = search.head.unwrap().signals.map(|signals| signals.text);
    assert_eq!(clues, Some(text));
}

#[gpui::test]
fn a_new_value_clears_a_reads_failure(cx: &mut TestAppContext) {
    let mut pane = Pane::new(cx);
    pane.show(KEY_A, "a", cx);
    pane.runtime(BridgeIdentifyState::Idle, cx);
    pane.reads.fail_cards(BridgeError::internal("the cards could not be read"));
    pane.hand_on(cx);
    pane.no_search(cx);
    assert!(pane.drawn(cx).unwrap().shown.unwrap().read.cards.is_err());

    pane.cards(cx);

    let read = pane.drawn(cx).unwrap().shown.unwrap().read;
    assert!(read.cards.unwrap().groups.is_empty());
}

#[gpui::test]
fn a_search_sends_one_call_with_the_typed_words(cx: &mut TestAppContext) {
    let mut pane = shown_pane(cx);
    pane.send(KEY_A, SearchCall::Search(words()), cx);
    pane.show(KEY_A, "a", cx);
    cx.run_until_parked();

    assert_eq!(
        pane.calls("start_candidate_search"),
        vec![RecordedCall::new("start_candidate_search", &format!("{KEY_A:?}, {:?}", words()))]
    );
}

#[gpui::test]
fn a_previous_candidates_buttons_send_no_call(cx: &mut TestAppContext) {
    let mut pane = shown_pane(cx);
    pane.show(KEY_B, "b", cx);
    pane.send(KEY_A, SearchCall::Search(words()), cx);

    assert!(pane.calls("start_candidate_search").is_empty());
}

#[gpui::test]
fn a_retry_keeps_what_shows_until_the_reads_answer(cx: &mut TestAppContext) {
    let failed = BridgeSourceSearchEntry {
        source: BridgeLookupCatalog::Discogs,
        state: BridgeSourceSearch::Failed { failure: BridgeLookupFailure::Network },
    };
    let mut pane = Pane::new(cx);
    pane.show(KEY_A, "a", cx);
    pane.runtime(BridgeIdentifyState::Idle, cx);
    pane.cards(cx);
    pane.search_head(cx);
    pane.search_sources(vec![failed.clone()], cx);
    pane.search_cards(cx);

    pane.send(KEY_A, SearchCall::RetryCatalogs, cx);

    assert_eq!(pane.calls("retry_candidate_search").len(), 1);
    let read = pane.drawn(cx).unwrap().shown.unwrap().read;
    assert_eq!(read.search.sources.unwrap().sources, [failed]);
}
