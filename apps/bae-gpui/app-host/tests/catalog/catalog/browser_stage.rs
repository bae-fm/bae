//! The Find online browser of one folder in a window, over a fake core.

use std::{cell::RefCell, collections::BTreeSet, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeCandidateCards, BridgeCandidateRuntimeSnapshot, BridgeError,
    BridgeIdentifyState, BridgeImportCandidateHead, BridgeMetadataPresentation,
    BridgeNeedsYouReason, BridgeSearchCards, BridgeSearchHead, BridgeSearchSources,
    BridgeShownIdentifyState, BridgeSourceSearchEntry, BridgeTypedSearchHead,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{
    fake_config, FakeBridgeHost, FakeCandidateSearch, FakeImages, FakeImportCandidateQueries,
    FakeImporter, RecordedCall,
};
use bae_gpui_fixtures::pressings;
use bae_gpui_release_editing::{
    FindOnlineBrowserParts, FindOnlineWindow, ImportOnlineMetadataBrowser,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    candidate_picks::{follow_picks, CandidatePicks, ReleaseSelectionFailure},
    commit_fields::CommitFields,
    desktop_subscriptions::ImportSelectionObservation,
    importer::ImporterWrites,
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
};
use bae_gpui_work_budgets::{musicbrainz_wait_answer, pressing_answer};
use gpui::{AppContext, Entity, Task};

use super::{bare_run, KEY, SELECT};
use crate::{
    component_window::{ComponentWindow, PaneHost},
    import_fixtures::candidate_head,
    stage::theme,
    test_strings::english,
    FakeApp,
};

type Browser = ImportOnlineMetadataBrowser<FakeImporter, FakeImages>;

pub(super) type Host = PaneHost<Browser>;

pub(super) struct BrowserStage {
    pub(super) window: ComponentWindow<Host>,
    pub(super) importer: Arc<FakeImporter>,
    pub(super) identify: Rc<FakeCandidateSearch>,
    pub(super) candidates: Arc<FakeImportCandidateQueries>,
    pub(super) selection: Entity<ImportSelectionObservation>,
    pub(super) picks: Entity<CandidatePicks<FakeImporter>>,
    /// The lines of the errors the person was told of.
    pub(super) errors: Rc<RefCell<Vec<String>>>,
    /// The pages the browser opened.
    opened_pages: Rc<RefCell<Vec<String>>>,
}

impl BrowserStage {
    /// The browser of the folder at [`KEY`], which identification found `state` for, with
    /// `cards` as its matches.
    pub(super) async fn open(state: BridgeIdentifyState, cards: BridgeCandidateCards) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let importer = FakeImporter::new(line.clone());
        let identify = Rc::new(FakeCandidateSearch::new(line.clone()));
        let candidates = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let errors: Rc<RefCell<Vec<String>>> = Rc::default();
        let parts = Rc::new(RefCell::new(None));
        let (commands, reads, queries, shown, made) =
            (importer.clone(), identify.clone(), candidates.clone(), errors.clone(), parts.clone());
        let opened_pages: Rc<RefCell<Vec<String>>> = Rc::default();
        let opened = opened_pages.clone();
        let window = ComponentWindow::open_in(app, move |window, cx| {
            let strings = english().into_entity(cx);
            let root = cx.focus_handle();
            root.focus(window, cx);
            let window_theme = GpuiWindowTheme::fixed(theme(), cx);
            let stack = cx.new(|cx| {
                Presentations::new(
                    root.clone(),
                    window_theme.clone(),
                    strings.clone(),
                    true,
                    window,
                    cx,
                )
            });
            let unanswered = UnansweredCount::default();
            let selection = cx.new(|_| {
                ImportSelectionObservation::new(
                    queries,
                    unanswered.clone(),
                    |error, _| panic!("{error}"),
                    |error| panic!("{error}"),
                )
            });
            let told = shown.clone();
            let picks = cx.new(|_| {
                CandidatePicks::new(
                    commands.clone(),
                    strings.clone(),
                    unanswered.clone(),
                    Rc::new(move |error, _| told.borrow_mut().push(format!("{error}"))),
                    |error| panic!("{error}"),
                )
            });
            let following =
                follow_picks(&picks, &selection, |error, _| panic!("{}", error.line), cx);
            let mut config = fake_config("library");
            config.discogs_key_needed = false;
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            let navigation = cx.new(|_| SettingsNavigation::default());
            let images = ImageStore::new(
                Arc::new(FakeImages::new(line.clone())),
                cx.background_executor().clone(),
            );
            let config = cx.new(|_| config);
            // The browser shows no field, so none has text to store or a change to send.
            let commit: CommitFields = Rc::new(|_| Task::ready(Ok(())));
            let browser = cx.new(|cx| {
                ImportOnlineMetadataBrowser::new(
                    FindOnlineBrowserParts::new(
                        commands,
                        unanswered,
                        reads,
                        selection.clone(),
                        picks.clone(),
                        commit,
                        config,
                        FindOnlineWindow::new(
                            images,
                            strings,
                            window_theme,
                            stack.clone(),
                            navigation,
                            ui,
                        ),
                        Rc::new(|_, _| panic!("Settings does not open")),
                        Rc::new(move |url, _, _| opened.borrow_mut().push(url.to_string())),
                        Rc::new(move |error: BridgeError, _| {
                            shown.borrow_mut().push(format!("{error}"))
                        }),
                        Rc::new(|error| panic!("{error}")),
                    ),
                    ImporterWrites::default(),
                    window,
                    cx,
                )
            });
            *made.borrow_mut() = Some((selection, picks));
            PaneHost { pane: browser, stack, root, following: following.into() }
        })
        .await;
        let (selection, picks) = parts.borrow_mut().take().expect("the window was built");
        let mut stage =
            Self { window, importer, identify, candidates, selection, picks, errors, opened_pages };
        stage.select();
        stage.answer_identify(state, cards);
        stage
    }

    /// Select the folder, and answer its reads with a pane that core opens on Find online.
    fn select(&mut self) {
        let selection = self.selection.clone();
        self.window.app.cx.update(|cx| {
            let keys = BTreeSet::from([KEY.to_vec()]);
            selection
                .update(cx, |selection, cx| selection.take_selection(&keys, Some(KEY.to_vec()), cx))
        });
        let key = KEY.to_vec();
        let reads = &self.candidates;
        reads.tracks.answer(key.clone(), None);
        reads.summary.answer(key.clone(), None);
        reads.filed_album.answer(key.clone(), None);
        reads.images.answer(key.clone(), None);
        reads.album_artists.answer(key.clone(), None);
        reads.files.answer(key.clone(), None);
        reads.left_out.answer(key.clone(), None);
        self.answer_head();
    }

    /// Answer the folder's head read again, as a change to anything about it does.
    pub(super) fn answer_head(&mut self) {
        self.answer_head_needing(None);
    }

    /// Answer the folder's head read with what the folder waits on the person for.
    pub(super) fn answer_head_needing(&mut self, needs_you: Option<BridgeNeedsYouReason>) {
        self.answer_head_with(|head| head.live.needs_you = needs_you);
    }

    /// Answer the folder's head read with a drafting folder's head, as `change` leaves it.
    pub(super) fn answer_head_with(&mut self, change: impl FnOnce(&mut BridgeImportCandidateHead)) {
        let mut head = candidate_head(KEY, "audio", BridgeMetadataPresentation::FindOnline);
        change(&mut head);
        self.candidates.head.answer(KEY.to_vec(), Some(head));
        self.window.app.settle().unwrap();
    }

    /// Answer the five reads of the folder's identification.
    pub(super) fn answer_identify(
        &mut self,
        state: BridgeIdentifyState,
        cards: BridgeCandidateCards,
    ) {
        self.answer_runtime(BridgeShownIdentifyState::State { state }, cards);
        self.identify.owe_search_head(BridgeSearchHead {
            typed: None,
            signals: None,
            artwork_image: None,
        });
        self.identify.owe_search_sources(BridgeSearchSources { sources: Vec::new() });
        self.identify.owe_search_cards(BridgeSearchCards { groups: Vec::new() });
        self.window.app.settle().unwrap();
    }

    /// Answer what the folder's identification is at, and its matches.
    fn answer_runtime(
        &mut self,
        identify_state: BridgeShownIdentifyState,
        cards: BridgeCandidateCards,
    ) {
        let has_groups = !cards.groups.is_empty();
        self.identify.owe_runtime(BridgeCandidateRuntimeSnapshot {
            identify_state,
            has_groups,
            musicbrainz_busy: false,
        });
        self.identify.owe_cards(cards);
        self.window.app.settle().unwrap();
    }

    /// Put the folder on the identification queue.
    pub(super) fn answer_queued(&mut self) {
        let cards = BridgeCandidateCards { groups: Vec::new() };
        self.answer_runtime(BridgeShownIdentifyState::Queued, cards);
    }

    /// Answer the folder's runtime with its identification at `state`, and MusicBrainz keeping
    /// the folder waiting or not, which `interaction` counts.
    pub(super) fn answer_busy(
        &mut self,
        interaction: &'static str,
        state: BridgeIdentifyState,
        musicbrainz_busy: bool,
    ) {
        let runtime = BridgeCandidateRuntimeSnapshot {
            has_groups: matches!(state, BridgeIdentifyState::Found { .. }),
            identify_state: BridgeShownIdentifyState::State { state },
            musicbrainz_busy,
        };
        let identify = self.identify.clone();
        let budget = musicbrainz_wait_answer(interaction);
        self.window.app.counted(budget, |_| identify.owe_runtime(runtime));
    }

    /// Where the folder's pane stands, which core opens on Find online.
    pub(super) fn presentation(&mut self) -> BridgeMetadataPresentation {
        let selection = self.selection.clone();
        self.window.app.cx.update(|cx| {
            let state = selection.read(cx).state().expect("the folder's pane shows");
            state.read(cx).presentation(BridgeMetadataPresentation::FindOnline)
        })
    }

    /// Answer the head and the sources of a typed search.
    pub(super) fn answer_search(
        &mut self,
        typed: Option<BridgeTypedSearchHead>,
        sources: Vec<BridgeSourceSearchEntry>,
    ) {
        self.identify.owe_search_head(BridgeSearchHead {
            typed,
            signals: None,
            artwork_image: None,
        });
        self.identify.owe_search_sources(BridgeSearchSources { sources });
        self.window.app.settle().unwrap();
    }

    /// Answer the matches of a typed search.
    pub(super) fn answer_search_cards(&mut self, cards: BridgeSearchCards) {
        self.identify.owe_search_cards(cards);
        self.window.app.settle().unwrap();
    }

    /// How many spinners a screen reader hears.
    pub(super) fn spinners(&mut self) -> usize {
        self.window.input.activate_accessibility();
        let nodes = self.window.input.read_in_order().into_iter();
        nodes.filter(|node| node["aria"]["role"] == "ProgressIndicator").count()
    }

    pub(super) fn opened_pages(&self) -> Vec<String> {
        self.opened_pages.borrow().clone()
    }

    /// Press `id`.
    pub(super) fn press(&mut self, interaction: &'static str, id: &'static str) {
        self.window.input(interaction, |input| input.click(id));
    }

    pub(super) fn calls(&self, name: &str) -> Vec<RecordedCall> {
        self.window.app.host.line.calls_of(name)
    }

    /// The picks core was asked for.
    pub(super) fn picks_asked(&self) -> Vec<RecordedCall> {
        self.calls(SELECT)
    }

    pub(super) fn has(&mut self, id: &'static str) -> bool {
        self.window.input.visual.debug_bounds(id).is_some()
    }

    pub(super) fn times_painted(&mut self, words: &str) -> usize {
        self.window.times_painted(words)
    }

    /// The failure the folder's pick keeps, when it has one.
    pub(super) fn failure(&mut self) -> Option<ReleaseSelectionFailure> {
        let picks = self.picks.clone();
        self.window.app.cx.update(|cx| picks.read(cx).failure(KEY).cloned())
    }

    /// The line of the failure the folder's row states.
    pub(super) fn failure_line(&mut self) -> String {
        self.failure().expect("a row states a failure").error.line
    }

    /// Leave the folder, which ends its reads, and close the window.
    pub(super) fn finish(self) {
        let selection = self.selection.clone();
        self.window.app.cx.update(|cx| {
            selection.update(cx, |selection, cx| selection.selection_changed(None, cx))
        });
        self.window.app.settle().unwrap();
        self.window.finish();
    }

    /// Press `id`, whose pick core is asked for, then hand on the answer of its read.
    pub(super) fn press_and_answer(&mut self, interaction: &'static str, id: &'static str) {
        self.press_and_answer_call(interaction, id, SELECT);
    }

    /// Press `id`, which asks core for `call`, then hand on its answer.
    pub(super) fn press_and_answer_call(
        &mut self,
        interaction: &'static str,
        id: &'static str,
        call: &'static str,
    ) {
        let line = self.window.app.host.line.clone();
        line.hold(call);
        let asked = self.calls(call).len();
        self.window.input(interaction, |input| input.click(id));
        assert_eq!(self.calls(call).len(), asked + 1, "{call}");
        self.window.app.counted(pressing_answer("Core answers"), |_| line.release(call));
    }

    /// The diagnostic under the failure the folder's row states.
    pub(super) fn failure_detail(&mut self) -> Option<String> {
        self.failure().expect("a row states a failure").error.detail
    }

    /// Whether a pick of the folder's waits on core.
    pub(super) fn applying(&mut self) -> bool {
        let picks = self.picks.clone();
        self.window.app.cx.update(|cx| picks.read(cx).is_applying(KEY))
    }
}

/// A found state whose matches are the `rows` of one album.
pub(super) fn found(
    rows: Vec<bae_gpui_bae_kit::BridgePressing>,
) -> (BridgeIdentifyState, BridgeCandidateCards) {
    let state = BridgeIdentifyState::Found {
        run: Some(bare_run()),
        track_count: 9,
        narrowed_out_count: 0,
        folder_check: None,
        offers_shared_album: false,
        cover_failure: None,
    };
    let groups = vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)];
    (state, BridgeCandidateCards { groups })
}
