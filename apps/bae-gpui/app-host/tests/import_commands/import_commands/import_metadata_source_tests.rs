use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{bridge_words::LocalizedFailure, BridgeError, BridgeMetadataPresentation};
use bae_gpui_components::WriteQueue;
use bae_gpui_fake_core::{FakeImporter, FakePreviewAudio};
use bae_gpui_release_editing::{ImportMappingFlow, ImportMappingServices, ReleaseFieldWriter};
use bae_gpui_services::{
    candidate_pane_state::{FindOnlineSection, PaneMove},
    candidate_picks::{follow_picks, CandidatePicks},
    commit_fields::FieldNotStored,
};
use gpui::{AnyWindowHandle, AppContext, Empty, Subscription, TestAppContext, Window};

use super::{commands_sent, commit_fields, head, Pane, KEY};
use crate::test_strings::english;

type Services = ImportMappingServices<FakeImporter, FakePreviewAudio>;

/// A command of the Metadata menu.
type Replace =
    fn(Vec<u8>, &ReleaseFieldWriter, &WriteQueue, &Rc<Services>, &Window, &mut gpui::App);

/// The mapping flow over a pane that shows the candidate.
struct Sources {
    pane: Pane,
    importer: Arc<FakeImporter>,
    services: Rc<Services>,
    writer: ReleaseFieldWriter,
    covers: WriteQueue,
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
        let strings = cx.new(|_| english());
        let picks = cx.new(|_| {
            CandidatePicks::new(
                importer.clone(),
                strings.clone(),
                pane.count.clone(),
                Rc::new(|error, _| panic!("{error}")),
                |error| panic!("{error}"),
            )
        });
        let following = cx.update(|cx| follow_picks(&picks, &pane.pane, cx));
        let errors: Rc<RefCell<Vec<String>>> = Rc::default();
        let shown = errors.clone();
        let services = ImportMappingServices::new(
            importer.clone(),
            pane.pane.clone(),
            picks,
            commit_fields(&pane.line, stored),
            Arc::new(FakePreviewAudio::default()),
            Rc::new(|_, _, _, _, _| panic!("no document opens")),
            Rc::new(|_, _, _, _| panic!("no image opens")),
            Rc::new(move |error, _| shown.borrow_mut().push(error.line)),
            strings,
            pane.count.clone(),
        );
        let services = Rc::new(services);
        let writer = ImportMappingFlow::actions(KEY.to_vec(), &services).writer;
        let covers = WriteQueue::default();
        let window = cx.add_window(|_, _| Empty).into();
        Self { pane, importer, services, writer, covers, window, errors, _following: following }
    }

    fn clear(&self, cx: &mut TestAppContext) {
        self.replace(ImportMappingFlow::clear_metadata, cx);
    }

    fn reset(&self, cx: &mut TestAppContext) {
        self.replace(ImportMappingFlow::reset_to_file_metadata, cx);
    }

    fn replace(&self, command: Replace, cx: &mut TestAppContext) {
        let replaced = cx.update_window(self.window, |_, window, cx| {
            let (writer, covers, services) = (&self.writer, &self.covers, &self.services);
            command(KEY.to_vec(), writer, covers, services, window, cx);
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
    let calls = test.pane.line.calls();
    let cleared = calls.iter().find(|call| call.name == "clear_candidate_metadata").unwrap();
    assert_eq!(cleared.arguments, format!("{KEY:?}"));
    test.assert_no_errors();
}

#[gpui::test]
fn the_draft_can_be_reset_to_tags_again_without_clearing_metadata(cx: &mut TestAppContext) {
    let test = Sources::new(cx);

    for _ in 0..2 {
        test.move_pane(PaneMove::FindOnline, cx);
        test.reset(cx);
        test.pane.settle(cx);
        assert_eq!(test.pane.presentation(cx), BridgeMetadataPresentation::Draft);
    }

    test.assert_sent(
        &["end_editing", "read_candidate_file_tags", "end_editing", "read_candidate_file_tags"],
        cx,
    );
}
