use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeError, BridgeMetadataPresentation,
    BridgeMetadataProvenance,
};
use bae_gpui_fake_core::{FakeImporter, FakePreviewAudio};
use bae_gpui_release_editing::{ImportMappingFlow, ImportMappingServices};
use bae_gpui_services::{
    candidate_pane_state::{FindOnlineSection, PaneMove},
    candidate_picks::{follow_picks, CandidatePicks},
    commit_fields::FieldNotStored,
    importer::ImporterWrites,
};
use gpui::{AnyWindowHandle, AppContext, Empty, Subscription, TestAppContext, Window};

use super::{commands_sent, commit_fields, head, Pane, KEY};
use crate::{import_fixtures::candidate_summary, test_strings::english};

type Services = ImportMappingServices<FakeImporter, FakePreviewAudio>;

/// A command of the Metadata menu.
type Replace = fn(Vec<u8>, &Rc<Services>, &Window, &mut gpui::App);

/// The mapping flow over a pane that shows the candidate.
struct Sources {
    pane: Pane,
    importer: Arc<FakeImporter>,
    services: Rc<Services>,
    window: AnyWindowHandle,
    errors: Rc<RefCell<Vec<String>>>,
    _following: [Subscription; 2],
}

impl Sources {
    fn new(cx: &mut TestAppContext) -> Self {
        Self::committing(Ok(()), cx)
    }

    /// The flow over a commit of the focused field that answers `stored`.
    fn committing(stored: Result<(), FieldNotStored>, cx: &mut TestAppContext) -> Self {
        let pane = Pane::showing(cx);
        let importer = FakeImporter::new(pane.line.clone());
        let strings = cx.update(|cx| english().into_entity(cx));
        let picks = cx.new(|_| {
            CandidatePicks::new(
                importer.clone(),
                strings.clone(),
                pane.count.clone(),
                Rc::new(|error, _| panic!("{error}")),
                |error| panic!("{error}"),
            )
        });
        let following = cx
            .update(|cx| follow_picks(&picks, &pane.pane, |error, _| panic!("{}", error.line), cx));
        let errors: Rc<RefCell<Vec<String>>> = Rc::default();
        let shown = errors.clone();
        let services = ImportMappingServices::new(
            importer.clone(),
            pane.pane.clone(),
            picks,
            commit_fields(&pane.line, stored),
            ImporterWrites::default(),
            Arc::new(FakePreviewAudio::default()),
            Rc::new(|_, _, _, _, _| panic!("no document opens")),
            Rc::new(|_, _, _, _| panic!("no image opens")),
            Rc::new(move |error, _| shown.borrow_mut().push(error.line)),
            strings,
            pane.count.clone(),
        );
        let services = Rc::new(services);
        let window = cx.add_window(|_, _| Empty).into();
        Self { pane, importer, services, window, errors, _following: following }
    }

    fn clear(&self, cx: &mut TestAppContext) {
        self.replace(ImportMappingFlow::clear_metadata, cx);
    }

    fn reset(&self, cx: &mut TestAppContext) {
        self.replace(ImportMappingFlow::reset_to_file_metadata, cx);
    }

    fn replace(&self, command: Replace, cx: &mut TestAppContext) {
        let replaced = cx.update_window(self.window, |_, window, cx| {
            command(KEY.to_vec(), &self.services, window, cx);
        });
        replaced.expect("the window is open");
    }

    fn move_pane(&self, pane_move: PaneMove, cx: &mut TestAppContext) {
        cx.update(|cx| ImportMappingFlow::move_pane(pane_move, KEY, &self.services, cx));
    }

    fn assert_sent(&self, expected: &[&str], cx: &TestAppContext) {
        self.pane.settle(cx);
        assert_eq!(commands_sent(&self.pane.line), expected);
    }

    fn assert_no_errors(&self) {
        assert_eq!(*self.errors.borrow(), Vec::<String>::new());
    }
}

#[gpui::test]
fn clear_reports_failure(cx: &mut TestAppContext) {
    let test = Sources::new(cx);
    let refused = BridgeError::config("Source changed");
    test.importer.failures.lock().unwrap().push_back(refused.clone());

    test.clear(cx);
    test.pane.settle(cx);

    let line = refused.display_error(&english()).unwrap().line;
    assert_eq!(*test.errors.borrow(), [format!("Could not save that change: {line}")]);
    test.assert_sent(&["end_editing", "clear_candidate_metadata"], cx);
}

#[gpui::test]
fn choosing_a_surface_stays_in_the_pane(cx: &mut TestAppContext) {
    let test = Sources::new(cx);

    test.move_pane(PaneMove::FindOnline, cx);
    assert_eq!(test.pane.presentation(cx), BridgeMetadataPresentation::FindOnline);

    test.pane.reads.head.answer(KEY.to_vec(), Some(head(BridgeMetadataPresentation::Draft)));
    test.pane.settle(cx);
    assert_eq!(test.pane.presentation(cx), BridgeMetadataPresentation::FindOnline);
    test.assert_sent(&[], cx);
}

#[gpui::test]
fn reset_to_file_metadata_applies_the_folders_own_metadata(cx: &mut TestAppContext) {
    let test = Sources::new(cx);

    test.reset(cx);

    test.assert_sent(&["end_editing", "read_candidate_file_tags"], cx);
    assert_eq!(test.pane.line.arguments("read_candidate_file_tags"), [format!("{KEY:?}")]);
    test.assert_no_errors();
}

#[gpui::test]
fn automatic_asks_core(cx: &mut TestAppContext) {
    let test = Sources::new(cx);

    for _ in 0..2 {
        cx.update(|cx| ImportMappingFlow::identify(KEY.to_vec(), &test.services, cx));
    }
    test.pane.settle(cx);

    let asked = commands_sent(&test.pane.line);
    let count = |name| asked.iter().filter(|call| *call == name).count();
    assert_eq!(count("identify_automatically"), 2);
    assert_eq!(asked.len(), count("identify_automatically") + count("end_editing"));
    assert_eq!(test.pane.presentation(cx), BridgeMetadataPresentation::FindOnline);
    let state = test.pane.state(cx);
    state.read_with(cx, |state, _| assert_eq!(state.section(), FindOnlineSection::Automatic));
    test.assert_no_errors();
}

#[gpui::test]
fn identifying_with_a_field_that_is_not_stored_stays_on_the_draft(cx: &mut TestAppContext) {
    let test = Sources::committing(Err(FieldNotStored), cx);

    cx.update(|cx| ImportMappingFlow::identify(KEY.to_vec(), &test.services, cx));

    test.assert_sent(&["end_editing"], cx);
    assert_eq!(test.pane.presentation(cx), BridgeMetadataPresentation::Draft);
    test.assert_no_errors();
}

#[gpui::test]
fn clear_metadata_dispatches_command(cx: &mut TestAppContext) {
    let test = Sources::new(cx);

    test.clear(cx);

    test.assert_sent(&["end_editing", "clear_candidate_metadata"], cx);
    let cleared = test.pane.line.arguments("clear_candidate_metadata");
    assert_eq!(cleared[0], format!("{KEY:?}"));
    test.assert_no_errors();
}

#[gpui::test]
fn the_draft_can_be_reset_to_tags_again_without_clearing_metadata(cx: &mut TestAppContext) {
    let test = Sources::new(cx);

    for _ in 0..2 {
        test.move_pane(PaneMove::FindOnline, cx);
        test.reset(cx);
        test.pane.settle(cx);
        // Core reads the draft from the files and sends it to the open read.
        let mut draft = candidate_summary("Album", "2000");
        draft.metadata_provenance = Some(BridgeMetadataProvenance::FileMetadata);
        test.pane.reads.summary.answer(KEY.to_vec(), Some(draft));
        test.pane.settle(cx);
        assert_eq!(test.pane.presentation(cx), BridgeMetadataPresentation::Draft);
    }

    test.assert_sent(
        &["end_editing", "read_candidate_file_tags", "end_editing", "read_candidate_file_tags"],
        cx,
    );
    let key = format!("{KEY:?}");
    assert_eq!(test.pane.line.arguments("read_candidate_file_tags"), [key.clone(), key]);
    let provenance = test.pane.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).expect("the pane shows a candidate");
        shown.summary.read(cx).as_ref().and_then(|draft| draft.metadata_provenance.clone())
    });
    assert_eq!(provenance, Some(BridgeMetadataProvenance::FileMetadata));
}
