//! Picking a pressing is a decision about one folder: looking at another candidate, or at none,
//! neither cancels the read nor loses where it lands.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, BridgeCandidateImages, BridgeError, BridgeImportCandidateHead,
    BridgeMetadataPresentation,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImportCandidateQueries, FakeImporter, OwedAnswers};
use bae_gpui_services::{
    candidate_pane_state::{FindOnlineSection, PaneMove},
    candidate_picks::{follow_picks, CandidatePicks},
    desktop_subscriptions::ImportSelectionObservation,
};
use bae_gpui_test_support::Settling;
use gpui::{App, AppContext, Entity, Subscription, TestAppContext};

use super::pressing_link;
use crate::{import_fixtures::candidate_head, test_strings::english};

const KEY: &[u8] = b"candidate";
const AUDIO: &str = "scanned-audio-a";
const SELECT: &str = "select_candidate_release";

fn head(audio: &str) -> BridgeImportCandidateHead {
    candidate_head(KEY, audio, BridgeMetadataPresentation::Draft)
}

struct Test {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    reads: Arc<FakeImportCandidateQueries>,
    commands: Arc<FakeImporter>,
    pane: Entity<ImportSelectionObservation>,
    picks: Entity<CandidatePicks<FakeImporter>>,
    /// The lines of the errors the person was told of.
    told: Rc<RefCell<Vec<String>>>,
    _following: [Subscription; 2],
}

impl Test {
    /// A pane showing the candidate, with every command's answer held until a test releases it.
    fn showing_the_candidate(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let reads = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let commands = FakeImporter::new(line.clone());
        let strings = cx.update(|cx| english().into_entity(cx));
        let pane = cx.new(|_| {
            ImportSelectionObservation::new(
                reads.clone(),
                count.clone(),
                |error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
        });
        let picks = cx.new(|_| {
            CandidatePicks::new(
                commands.clone(),
                strings,
                count.clone(),
                Rc::new(|error, _| panic!("{error}")),
                |error| panic!("{error}"),
            )
        });
        let told: Rc<RefCell<Vec<String>>> = Rc::default();
        let telling = told.clone();
        let refused = move |error: DisplayError, _: &mut App| telling.borrow_mut().push(error.line);
        let following = cx.update(|cx| follow_picks(&picks, &pane, refused, cx));
        line.hold(SELECT);
        let test = Self {
            line,
            count,
            settling,
            reads,
            commands,
            pane,
            picks,
            told,
            _following: following,
        };
        test.select(Some(KEY), cx);
        test.answer_reads(Some(AUDIO), cx);
        test
    }

    fn select(&self, key: Option<&[u8]>, cx: &mut TestAppContext) {
        self.pane.update(cx, |pane, cx| pane.selection_changed(key.map(<[u8]>::to_vec), cx));
        cx.run_until_parked();
    }

    /// Answer each read of the candidate's pane; no `audio` answers the head absent, as core
    /// does for a key that names no scanned folder.
    fn answer_reads(&self, audio: Option<&str>, cx: &TestAppContext) {
        let key = KEY.to_vec();
        self.reads.head.answer(key.clone(), audio.map(head));
        self.reads.summary.answer(key.clone(), None);
        self.reads.album_artists.answer(key.clone(), None);
        self.reads.tracks.answer(key.clone(), None);
        self.reads.files.answer(key.clone(), None);
        self.reads.images.answer(key.clone(), None::<BridgeCandidateImages>);
        self.reads.filed_album.answer(key.clone(), None);
        self.reads.left_out.answer(key, None);
        self.settle(cx);
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn pick(&self, cx: &mut TestAppContext) {
        self.picks.update(cx, |picks, cx| {
            drop(picks.pick(
                KEY.to_vec(),
                AUDIO.into(),
                pressing_link(),
                gpui::Task::ready(Ok(())),
                cx,
            ));
        });
        self.settle(cx);
    }

    fn land(&self, cx: &TestAppContext) {
        self.line.release(SELECT);
        self.settle(cx);
    }

    fn assert_applying(&self, expected: bool, cx: &TestAppContext) {
        self.picks.read_with(cx, |picks, _| {
            assert_eq!(picks.is_applying(KEY), expected);
            assert_eq!(
                picks.loading_pick(KEY).map(|pick| pick.release.clone()),
                expected.then(|| pressing_link().record)
            );
        });
    }

    fn command_pending(&self) -> bool {
        self.line.snapshot().pending_calls.iter().any(|call| call.name == SELECT)
    }

    /// Core goes on with a cancelled pick it was asked for, and its answer changes nothing.
    fn assert_the_answer_changes_nothing(&self, cx: &TestAppContext) {
        assert!(self.command_pending());
        self.land(cx);
        assert!(!self.command_pending());
        self.assert_applying(false, cx);
        self.picks.read_with(cx, |picks, _| assert!(picks.failure(KEY).is_none()));
    }
}

#[gpui::test]
fn deselecting_leaves_the_pick_in_flight(cx: &mut TestAppContext) {
    let test = Test::showing_the_candidate(cx);
    test.pick(cx);

    test.select(None, cx);

    test.assert_applying(true, cx);
    assert!(test.command_pending());
}

#[gpui::test]
fn re_reading_finds_the_pick_in_flight(cx: &mut TestAppContext) {
    let test = Test::showing_the_candidate(cx);
    test.pick(cx);
    test.select(None, cx);

    test.select(Some(KEY), cx);
    test.answer_reads(Some(AUDIO), cx);
    test.assert_applying(true, cx);

    let state = test.pane.read_with(cx, |pane, _| pane.state().unwrap().clone());
    state.update(cx, |state, cx| {
        state.move_pane(PaneMove::Open(FindOnlineSection::Search), cx);
    });
    test.land(cx);
    test.assert_applying(false, cx);
    state.read_with(cx, |state, _| {
        let opens_on = BridgeMetadataPresentation::FindOnline;
        assert_eq!(state.presentation(opens_on), BridgeMetadataPresentation::Draft);
        assert_eq!(state.section(), FindOnlineSection::Search);
    });
}

#[gpui::test]
fn landing_with_nothing_selected_ends(cx: &mut TestAppContext) {
    let test = Test::showing_the_candidate(cx);
    test.pick(cx);
    test.select(None, cx);

    test.land(cx);

    test.assert_applying(false, cx);
    test.picks.read_with(cx, |picks, _| assert!(picks.failure(KEY).is_none()));
    test.pane.read_with(cx, |pane, _| assert!(pane.state().is_none()));
}

#[gpui::test]
fn failing_with_nothing_selected_keeps_its_line(cx: &mut TestAppContext) {
    let test = Test::showing_the_candidate(cx);
    test.commands
        .outcomes
        .lock()
        .unwrap()
        .push_back(Err(BridgeError::internal("Release details unavailable")));
    test.pick(cx);
    test.select(None, cx);

    test.land(cx);

    test.assert_applying(false, cx);
    test.picks.read_with(cx, |picks, _| {
        let failure = picks.failure(KEY).unwrap();
        assert_eq!(failure.release, pressing_link().record);
        assert!(failure.error.line.starts_with("Failed to load release details: "));
        // No list shows the row, so an alert says the line too.
        assert_eq!(*test.told.borrow(), std::slice::from_ref(&failure.error.line));
    });
}

#[gpui::test]
fn changed_audio_cancels_the_pick(cx: &mut TestAppContext) {
    let test = Test::showing_the_candidate(cx);
    test.pick(cx);

    test.reads.head.answer(KEY.to_vec(), Some(head("scanned-audio-b")));
    test.settle(cx);

    test.assert_applying(false, cx);
    test.assert_the_answer_changes_nothing(cx);
}

#[gpui::test]
fn a_removed_candidate_cancels_the_pick(cx: &mut TestAppContext) {
    let test = Test::showing_the_candidate(cx);
    test.pick(cx);
    assert!(test.command_pending());

    // The folder is gone by the time the person selects it again.
    test.select(None, cx);
    test.select(Some(KEY), cx);
    test.answer_reads(None, cx);

    test.assert_applying(false, cx);
    test.assert_the_answer_changes_nothing(cx);
}
