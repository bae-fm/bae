mod gpui_import_bulk_resize_tests;
mod gpui_import_bulk_tests;
mod gpui_import_window_tests;
mod gpui_preview_overlay_tests;
mod import_list_action_wait_tests;
mod import_pane_lookup_tests;
mod import_pane_lookup_tests_cover;
mod import_refused_folders_tests;
mod import_window_leaving_tests;
mod modal_focus_tests;
mod section_stage;

use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports, theme::GpuiWindowTheme, BridgeCandidateAction,
    BridgeCandidateActionGroup, BridgeDropboxLocation, BridgeImportDestination,
    BridgeRecordedStorage, BridgeSelectionOffer, BridgeSelectionSummary, BridgeStorageLocation,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{
    fake_config, fake_seed, FakeImportList, FakeImportListFixtures, OwedAnswers,
};
use bae_gpui_import_window::GpuiImportBulk;
use bae_gpui_services::{
    import_candidate_action_offer::ImportCandidateActionOffer, import_selection::ImportSelection,
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, AppContext, Entity, TestAppContext, WindowHandle};

use crate::{component_window::PaneHost, import_fixtures};
use crate::{stage::theme, test_strings::english};

const HERE: &[u8] = b"/music/Here";
const THERE: &[u8] = b"/music/There";

/// A window of the pane for several folders over the fake import list, with the stack its
/// pop-up opens in.
type PaneWindow = PaneHost<GpuiImportBulk>;

struct Bulk {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    counter: ViewWorkCounter,
    fake: Rc<FakeImportList>,
    selection: Entity<ImportSelection>,
    config: ConfigStore,
    handle: WindowHandle<PaneWindow>,
    window: HarnessWindow,
    performed: Rc<RefCell<Vec<BridgeCandidateAction>>>,
    chosen: Rc<RefCell<Vec<BridgeImportDestination>>>,
}

/// Where a library that syncs stores it.
fn synced() -> BridgeRecordedStorage {
    BridgeRecordedStorage {
        location: Some(BridgeStorageLocation::Dropbox {
            location: BridgeDropboxLocation::SharedFolder { namespace_id: "library".into() },
            account_label: None,
            folder_label: None,
        }),
        access: None,
    }
}

/// Two folders, of which one can be imported and both skipped.
fn two_folders() -> BridgeSelectionSummary {
    use BridgeCandidateActionGroup::{Importing, Placement};
    let offer =
        |action, count, group| BridgeSelectionOffer { action, count, enabled: count > 0, group };
    let offers = vec![
        offer(BridgeCandidateAction::Import, 1, Importing),
        offer(BridgeCandidateAction::Combine, 0, Importing),
        offer(BridgeCandidateAction::Skip, 2, Placement),
    ];
    BridgeSelectionSummary { count: 2, single: None, offers }
}

fn keys() -> Vec<Vec<u8>> {
    vec![HERE.to_vec(), THERE.to_vec()]
}

impl Bulk {
    /// The pane over two selected folders, settled, in a window `height` tall.
    fn open(cx: &mut TestAppContext, height: f32) -> Self {
        Self::open_with(cx, height, FakeImportListFixtures::default())
    }

    fn open_with(
        cx: &mut TestAppContext,
        height: f32,
        mut fixtures: FakeImportListFixtures,
    ) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settling, counter) = cx.update(|cx| {
            cx.set_reduce_motion(true);
            focus::bind_keys(cx);
            (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx))
        });
        fixtures.selection.set(keys(), vec![Ok(two_folders())]);
        let fake = FakeImportList::new(line.clone(), fixtures);
        let strings = cx.update(|cx| english().into_entity(cx));
        let selection = cx.new(|_| {
            ImportSelection::new(
                fake.calls(),
                count.clone(),
                Rc::new(|error, _| panic!("{error}")),
                strings,
                Rc::new(|error, _| panic!("{error:?}")),
                |error| panic!("{error}"),
                BugReports::new(Arc::new(RecordingBugReporter::default())),
            )
        });
        selection.update(cx, |selection, cx| {
            selection.show_request(import_fixtures::request());
            assert!(selection.select_only(keys().into_iter().collect(), cx));
            selection.open(cx).expect("the selection is read");
        });
        let seed = fake_seed();
        let config = cx.update(|cx| {
            ConfigStore::new(fake_config("bulk"), seed.saving, seed.recorded_storage, cx)
        });
        let performed: Rc<RefCell<Vec<BridgeCandidateAction>>> = Rc::default();
        let chosen: Rc<RefCell<Vec<BridgeImportDestination>>> = Rc::default();
        let handle = cx.add_window({
            let (selection, config) = (selection.clone(), config.clone());
            let (performed, chosen) = (performed.clone(), chosen.clone());
            move |window, cx| {
                let window_theme = GpuiWindowTheme::fixed(theme(), cx);
                let strings = english().into_entity(cx);
                let root = cx.focus_handle();
                window.focus(&root, cx);
                let stack = cx.new(|cx| {
                    Presentations::new(
                        root.clone(),
                        window_theme.clone(),
                        strings.clone(),
                        false,
                        window,
                        cx,
                    )
                });
                let pane = cx.new(|cx| {
                    GpuiImportBulk::new(
                        selection,
                        config,
                        stack.clone(),
                        strings,
                        window_theme,
                        Rc::new(move |destination, _, _| chosen.borrow_mut().push(*destination)),
                        Rc::new(move |offer: ImportCandidateActionOffer, _, _| {
                            performed.borrow_mut().push(offer.action)
                        }),
                        cx,
                    )
                });
                PaneHost { pane, stack, root, following: Vec::new() }
            }
        });
        let mut window = HarnessWindow::new(handle.into(), cx);
        window.resize(size(px(800.), px(height)));
        window.scale(1.);
        window.visual.update(|window, _| window.activate_window());
        let bulk = Self {
            line,
            count,
            settling,
            counter,
            fake,
            selection,
            config,
            handle,
            window,
            performed,
            chosen,
        };
        bulk.settle(cx);
        bulk
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).expect("the pane settles");
    }

    /// Do `action` and hold its work to `budget`.
    fn counted(
        &mut self,
        cx: &mut TestAppContext,
        budget: WorkBudget,
        action: impl FnOnce(&mut Self, &mut TestAppContext),
    ) {
        self.counter.take();
        action(self, cx);
        self.settle(cx);
        budget.check(&self.counter.take()).unwrap();
    }

    /// Start *Skip* over the folders, which core holds until [`Self::finish_action`].
    fn start_action(&mut self, cx: &mut TestAppContext) {
        self.line.hold("run_selection_action");
        self.selection.update(cx, |selection, cx| {
            selection.run(BridgeCandidateAction::Skip, gpui::Task::ready(Ok(())), cx)
        });
        cx.run_until_parked();
        assert!(self.selection.read_with(cx, |selection, _| selection.is_running()));
    }

    fn finish_action(&mut self, cx: &mut TestAppContext) {
        self.line.release("run_selection_action");
        self.settle(cx);
    }

    /// The fixtures whose *Skip* over the folders finishes.
    fn skipping() -> FakeImportListFixtures {
        let mut fixtures = FakeImportListFixtures::default();
        fixtures.action.set(
            (import_fixtures::request(), BridgeCandidateAction::Skip, keys()),
            vec![Ok(Vec::new())],
        );
        fixtures
    }

    fn step_frames(&mut self, cx: &mut TestAppContext, frame: Duration, frames: usize) {
        for _ in 0..frames {
            cx.background_executor.advance_clock(frame);
            self.handle
                .update(cx, |_, window, cx| {
                    let callbacks = window.simulate_next_frame(cx);
                    ViewWorkCounter::callbacks(window, cx, callbacks);
                })
                .expect("the pane's window is open");
            cx.run_until_parked();
        }
    }

    /// Stop the reads the pane follows and close the window.
    fn close(mut self, cx: &mut TestAppContext) {
        let ended = self.selection.update(cx, ImportSelection::suspend);
        drop(ended);
        self.window.visual.update(|window, _| window.remove_window());
        cx.run_until_parked();
        self.line.check_for_failure().unwrap();
    }
}
