//! Identification in the import pane: the way to the Discogs key, and the picked candidate's
//! cover.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::BridgeText, theme::AccentChoice, BridgeCandidateDraftSummary,
    BridgeCoverImageSource, BridgeImageRef, BridgeLibraryImageType,
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_release_editing::FindOnlineDiscogsBar;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    settings_navigation::{SettingsNavigation, SettingsPage},
    ui_store::UiStore,
};
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

use super::{
    browser_stage::{found, BrowserStage},
    two_pressings, FIRST, FIRST_DETAILS, FIRST_RETRY, KEY, SECOND, SECOND_DETAILS, SELECT,
};
use crate::{
    component_window::{dark_theme, ComponentWindow},
    import_fixtures::{candidate_head, candidate_summary},
    selection_observation::Test,
    test_strings::english,
};
use bae_gpui_bae_kit::{
    BridgeCandidateCards, BridgeCandidateStage, BridgeCatalog, BridgeCatalogApplyStep,
    BridgeCatalogFailure, BridgeCoverFailure, BridgeError, BridgeErrorCategory, BridgeFailureLines,
    BridgeIdentifyState, BridgeLookupFailure, BridgeMetadataPresentation, BridgeNeedsYouReason,
    BridgePaneCommand, BridgePaneFailure, BridgeSideHeading,
};
use bae_gpui_components::ProgressStep;
use bae_gpui_work_budgets::{cancelled_answer, pressing_answer, read_failure};

struct BarWindow {
    root: FocusHandle,
    navigation: Entity<SettingsNavigation>,
    ui: Entity<UiStore>,
    open_focus: FocusHandle,
    dismiss_focus: FocusHandle,
    shown_on: Rc<Cell<Option<SettingsPage>>>,
}

impl Render for BarWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let navigation = self.navigation.clone();
        let shown_on = self.shown_on.clone();
        let strings = english();
        let bar = FindOnlineDiscogsBar {
            open_focus: &self.open_focus,
            dismiss_focus: &self.dismiss_focus,
        }
        .element(
            self.navigation.clone(),
            self.ui.clone(),
            dark_theme(AccentChoice::Mint),
            &strings,
            Rc::new(move |_, cx| shown_on.set(Some(navigation.read(cx).selected_page()))),
            cx,
        );
        ViewWorkCounter::root(focus::window_root(div().size_full(), &self.root).child(bar), cx)
    }
}

#[gpui::test]
async fn opening_the_discogs_key_selects_the_import_pane_before_presentation(
    _cx: &mut TestAppContext,
) {
    let mut fixture = ComponentWindow::open(|window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        let alert = cx.new(AppErrorAlert::new);
        BarWindow {
            root,
            navigation: cx.new(|_| SettingsNavigation::default()),
            ui: cx.new(|cx| UiStore::new(alert, cx)),
            open_focus: cx.focus_handle(),
            dismiss_focus: cx.focus_handle(),
            shown_on: Rc::default(),
        }
    })
    .await;

    fixture.input("Open the settings", |window| window.click("open-discogs-settings"));

    let shown_on = fixture.app.cx.read(|cx| fixture.window.read(cx).unwrap().shown_on.get());
    assert_eq!(shown_on, Some(SettingsPage::Import));
    fixture.finish();
}

fn cover() -> BridgeCoverImageSource {
    BridgeCoverImageSource::Library {
        image: BridgeImageRef {
            id: "front".into(),
            version: "1".into(),
            image_type: BridgeLibraryImageType::Cover,
        },
    }
}

fn summary_with_cover() -> BridgeCandidateDraftSummary {
    BridgeCandidateDraftSummary { cover: Some(cover()), ..candidate_summary("Album Title", "") }
}

#[gpui::test]
fn a_picked_candidate_shows_its_cover(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"candidate";
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.summary.answer(key.to_vec(), Some(summary_with_cover()));
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);

    test.pane.read_with(cx, |pane, cx| {
        let summary = pane.shown(cx).unwrap().summary.read(cx).as_ref().unwrap();
        assert_eq!(summary.cover, Some(cover()));
    });
}

/// Two pressings on one card, whose rows take picks.
async fn matching_browser() -> BrowserStage {
    let (state, cards) = found(two_pressings());
    BrowserStage::open(state, cards).await
}

/// A browser whose pick of the first row's release fails with `error`.
async fn failed_pick(error: BridgeError) -> BrowserStage {
    let mut stage = matching_browser().await;
    stage.importer.outcomes.lock().unwrap().push_back(Err(error));
    stage.press_and_answer("Press a row whose read fails", FIRST);
    stage
}

fn diagnostic(category: BridgeErrorCategory, detail: &str) -> BridgeError {
    BridgeError::diagnostic(category, detail)
}

#[gpui::test]
async fn the_row_spins_while_the_read_runs(_cx: &mut TestAppContext) {
    let mut stage = matching_browser().await;
    stage.window.app.host.line.hold(SELECT);
    stage.press("Press a row", FIRST);

    let step = BridgeCatalogApplyStep::ReadingRelease { catalog: BridgeCatalog::MusicBrainz };
    let importer = stage.importer.clone();
    stage
        .window
        .counted(pressing_answer("The read names its step"), |_| importer.owe_step(Some(step)));

    let words = ProgressStep::catalog(step).label.text(&english());
    assert_eq!(stage.times_painted(&words), 1);
    assert_eq!(stage.spinners(), 1);
    stage.window.app.host.line.release(SELECT);
    stage.window.app.settle().unwrap();
    assert!(!stage.applying());
    stage.finish();
}

#[gpui::test]
async fn a_candidate_re_read_does_not_end_the_pick(_cx: &mut TestAppContext) {
    let mut stage = matching_browser().await;
    stage.window.app.host.line.hold(SELECT);
    stage.press("Press a row", FIRST);

    stage.answer_head();

    assert!(stage.applying());
    stage.press("Press the row being read", FIRST);
    assert_eq!(stage.picks_asked().len(), 1);
    stage.window.app.host.line.release(SELECT);
    stage.window.app.settle().unwrap();
    stage.finish();
}

#[gpui::test]
async fn the_pane_states_its_failed_command(_cx: &mut TestAppContext) {
    let mut stage = matching_browser().await;

    stage.answer_head_with(|head| {
        let BridgeCandidateStage::Drafting { pane_failure, .. } = &mut head.stage else {
            panic!("the folder is being drafted");
        };
        let error = diagnostic(BridgeErrorCategory::Database, "The lookups could not be saved");
        *pane_failure =
            Some(BridgePaneFailure { command: BridgePaneCommand::ChangeLookups, error });
    });

    assert!(stage.has("find-online-failure"), "the pane states the failure");
    stage.finish();
}

#[gpui::test]
async fn failed_read_keeps_its_error_on_the_release(_cx: &mut TestAppContext) {
    let error = diagnostic(BridgeErrorCategory::Import, "Provider returned 500");
    let mut stage = failed_pick(error).await;

    assert!(stage.has(FIRST_RETRY), "the row offers the retry");
    assert!(!stage.has("find-online-failure"), "the pane states no failure");
    assert!(stage.errors.borrow().is_empty(), "the person is told on the row alone");
    assert_eq!(stage.presentation(), BridgeMetadataPresentation::FindOnline);
    stage.finish();
}

/// The detail of a failure whose line leaves something out shows under its row's Details.
async fn keeps_detail(category: BridgeErrorCategory) {
    let detail = "Downloaded image could not be decoded: unsupported format";
    let mut stage = failed_pick(diagnostic(category, detail)).await;
    let line = stage.failure_line();
    assert_eq!(stage.times_painted(&line), 1);

    stage.press("Open a failure's details", FIRST_DETAILS);

    assert_eq!(stage.times_painted(detail), 1);
    stage.finish();
}

mod failure_detail_adding_to_line_is_kept {
    use super::*;

    #[gpui::test]
    async fn internal(_cx: &mut TestAppContext) {
        keeps_detail(BridgeErrorCategory::Internal).await;
    }

    #[gpui::test]
    async fn database(_cx: &mut TestAppContext) {
        keeps_detail(BridgeErrorCategory::Database).await;
    }

    #[gpui::test]
    async fn config(_cx: &mut TestAppContext) {
        keeps_detail(BridgeErrorCategory::Config).await;
    }

    #[gpui::test]
    async fn import_data(_cx: &mut TestAppContext) {
        keeps_detail(BridgeErrorCategory::ImportData).await;
    }

    #[gpui::test]
    async fn import(_cx: &mut TestAppContext) {
        keeps_detail(BridgeErrorCategory::Import).await;
    }
}

#[gpui::test]
async fn failure_line_saying_it_all_has_no_diagnostic(_cx: &mut TestAppContext) {
    let tied = BridgeErrorCategory::TiedMediums {
        sides: vec![BridgeSideHeading::Disc { disc: 2 }, BridgeSideHeading::Disc { disc: 4 }],
    };
    let detail =
        "the release's [Disc { disc: 2 }, Disc { disc: 4 }] fit the folder's audio equally";
    let mut stage = failed_pick(diagnostic(tied.clone(), detail)).await;

    let line = stage.failure_line();
    assert!(line.contains(&tied.text(&english())), "{line}");
    assert_eq!(stage.times_painted(&line), 1);
    assert!(!stage.has(FIRST_DETAILS));
    assert_eq!(stage.times_painted("Details"), 0);
    stage.finish();
}

#[gpui::test]
async fn replacement_failure_replaces_diagnostic(_cx: &mut TestAppContext) {
    let first = diagnostic(BridgeErrorCategory::Database, "Failure for first-release");
    let mut stage = failed_pick(first).await;
    let second = diagnostic(BridgeErrorCategory::Database, "Failure for second-release");
    stage.importer.outcomes.lock().unwrap().push_back(Err(second));

    stage.press_and_answer("Press another row whose read fails", SECOND);

    assert!(!stage.has(FIRST_DETAILS), "the first row states no failure");
    assert!(stage.has(SECOND_DETAILS));
    stage.press("Open a failure's details", SECOND_DETAILS);
    assert_eq!(stage.times_painted("Failure for second-release"), 1);
    assert_eq!(stage.times_painted("Failure for first-release"), 0);
    stage.finish();
}

#[gpui::test]
async fn cancelled_read_has_no_failure(_cx: &mut TestAppContext) {
    let mut stage = failed_pick(BridgeError::Cancelled).await;

    assert!(!stage.has(FIRST_RETRY));
    assert!(!stage.applying());
    assert!(stage.errors.borrow().is_empty());
    stage.finish();
}

/// A failed pick retried on its row writes once a press, shows the failure once, and the reads
/// answering again start no search of their own.
#[gpui::test]
async fn a_failed_pressing_retries_and_is_accepted_over_re_reads(_cx: &mut TestAppContext) {
    let error = diagnostic(BridgeErrorCategory::Import, "Provider returned 500");
    let mut stage = failed_pick(error).await;
    stage.answer_head();
    assert_eq!(stage.times_painted("Retry"), 1);

    stage.press_and_answer("Press Retry", FIRST_RETRY);
    stage.answer_head();

    assert_eq!(stage.picks_asked().len(), 2);
    assert_eq!(stage.times_painted("Retry"), 0);
    assert!(stage.calls("start_candidate_search").is_empty());
    assert!(stage.calls("rerun_identify_for_candidate").is_empty());
    stage.finish();
}

/// The pick's cover that could not be fetched says why under the matches, with a Retry of that
/// fetch alone.
#[gpui::test]
async fn a_failed_cover_offers_its_retry_under_the_matches(_cx: &mut TestAppContext) {
    let line = "MusicBrainz did not answer in time.";
    let (mut state, cards) = found(two_pressings());
    let BridgeIdentifyState::Found { cover_failure, .. } = &mut state else {
        unreachable!("`found` answers a found state")
    };
    *cover_failure = Some(BridgeCoverFailure::Lookup {
        failure: BridgeCatalogFailure {
            source: BridgeCatalog::MusicBrainz,
            failure: BridgeLookupFailure::Timeout,
        },
    });
    let mut stage = BrowserStage::open(state, cards).await;
    stage.answer_head();
    assert_eq!(stage.times_painted(line), 1);

    stage.press_and_answer_call(
        "Press Retry",
        "find-online-retry-failures",
        "retry_candidate_cover",
    );

    assert_eq!(stage.calls("retry_candidate_cover").len(), 1);
    assert!(stage.calls("rerun_identify_for_candidate").is_empty());
    let (state, cards) = found(two_pressings());
    stage.answer_identify(state, cards);
    assert_eq!(stage.times_painted(line), 0);
    stage.finish();
}

/// A browser of a folder that waits on the person, whose two matches are pressings of one album.
async fn waiting_browser() -> BrowserStage {
    let (mut state, cards) = found(two_pressings());
    let BridgeIdentifyState::Found { offers_shared_album, .. } = &mut state else {
        unreachable!("`found` answers a found state")
    };
    *offers_shared_album = true;
    let mut stage = BrowserStage::open(state, cards).await;
    stage.answer_head_needing(Some(BridgeNeedsYouReason::Matches { count: 2 }));
    stage
}

/// Press `id`, which sends `call` once and then shows the draft.
async fn answers_with_the_draft(id: &'static str, call: &'static str) {
    let mut stage = waiting_browser().await;

    stage.press_and_answer_call("Answer with the draft", id, call);

    assert_eq!(stage.calls(call).len(), 1);
    assert_eq!(stage.presentation(), BridgeMetadataPresentation::Draft);
    assert!(stage.errors.borrow().is_empty());
    stage.finish();
}

#[gpui::test]
async fn keep_my_info_keeps_the_draft_and_shows_it(_cx: &mut TestAppContext) {
    answers_with_the_draft("find-online-keep-own-draft", "keep_candidate_draft").await;
}

#[gpui::test]
async fn not_sure_links_the_shared_album_and_shows_the_draft(_cx: &mut TestAppContext) {
    answers_with_the_draft("find-online-link-shared-album", "link_candidate_shared_album").await;
}

#[gpui::test]
async fn a_failed_keep_my_info_is_told_and_keeps_the_pane(_cx: &mut TestAppContext) {
    let mut stage = waiting_browser().await;
    let error = diagnostic(BridgeErrorCategory::Database, "The draft could not be kept");
    stage.importer.outcomes.lock().unwrap().push_back(Err(error.clone()));

    stage.press_and_answer_call(
        "Keep my info and fail",
        "find-online-keep-own-draft",
        "keep_candidate_draft",
    );

    assert_eq!(*stage.errors.borrow(), [format!("{error}")]);
    assert_eq!(stage.presentation(), BridgeMetadataPresentation::FindOnline);
    stage.finish();
}

/// Press `id`, which sends `call`, change the folder's audio while core holds the call, and let core
/// answer, refusing when `refusing`: the answer is cancelled, so Find online stays and no error shows.
async fn changed_audio_cancels_the_answer(id: &'static str, call: &'static str, refusing: bool) {
    let mut stage = waiting_browser().await;
    if refusing {
        let error = diagnostic(BridgeErrorCategory::Database, "The answer is refused");
        stage.importer.outcomes.lock().unwrap().push_back(Err(error));
    }
    let line = stage.window.app.host.line.clone();
    line.hold(call);
    stage.press("Answer", id);
    assert_eq!(stage.calls(call).len(), 1);
    assert!(stage.applying());

    let mut head = candidate_head(KEY, "other-audio", BridgeMetadataPresentation::FindOnline);
    head.live.needs_you = Some(BridgeNeedsYouReason::Matches { count: 2 });
    stage.window.app.counted(pressing_answer("The folder's audio changes"), |_| {
        stage.candidates.head.answer(KEY.to_vec(), Some(head));
    });
    assert!(!stage.applying());
    stage.window.app.counted(cancelled_answer("Core answers"), |_| line.release(call));

    assert_eq!(stage.presentation(), BridgeMetadataPresentation::FindOnline);
    assert!(stage.window.shows(id));
    assert!(stage.errors.borrow().is_empty(), "{:?}", stage.errors.borrow());
    stage.finish();
}

mod a_change_of_the_audio_cancels_the_pending_answer {
    use super::*;

    #[gpui::test]
    async fn keep_my_info_answered(_cx: &mut TestAppContext) {
        changed_audio_cancels_the_answer(
            "find-online-keep-own-draft",
            "keep_candidate_draft",
            false,
        )
        .await;
    }

    #[gpui::test]
    async fn keep_my_info_refused(_cx: &mut TestAppContext) {
        changed_audio_cancels_the_answer(
            "find-online-keep-own-draft",
            "keep_candidate_draft",
            true,
        )
        .await;
    }

    #[gpui::test]
    async fn not_sure_answered(_cx: &mut TestAppContext) {
        changed_audio_cancels_the_answer(
            "find-online-link-shared-album",
            "link_candidate_shared_album",
            false,
        )
        .await;
    }

    #[gpui::test]
    async fn not_sure_refused(_cx: &mut TestAppContext) {
        changed_audio_cancels_the_answer(
            "find-online-link-shared-album",
            "link_candidate_shared_album",
            true,
        )
        .await;
    }
}

#[gpui::test]
async fn a_failed_read_of_the_matches_takes_the_place_of_what_follows_them(
    _cx: &mut TestAppContext,
) {
    let mut stage = waiting_browser().await;
    assert!(stage.window.shows("find-online-link-shared-album"));
    assert!(stage.window.shows("find-online-keep-own-draft"));

    let error = diagnostic(BridgeErrorCategory::Database, "The matches would not read");
    let failing = read_failure("The read of the matches fails");
    stage.window.app.counted(failing, |_| stage.identify.fail_cards(error));

    assert!(stage.window.shows("find-online-cards-error-details"));
    assert!(!stage.window.shows("find-online-link-shared-album"));
    assert!(!stage.window.shows("find-online-keep-own-draft"));
    stage.finish();
}

/// A browser of a folder on the identification queue.
async fn queued_browser() -> BrowserStage {
    let mut stage = matching_browser().await;
    stage.answer_queued();
    stage
}

#[gpui::test]
async fn cancel_takes_the_folder_off_the_queue_and_shows_the_draft(_cx: &mut TestAppContext) {
    let mut stage = queued_browser().await;

    stage.press_and_answer_call(
        "Cancel identification",
        "find-online-cancel",
        "cancel_candidate_identification",
    );

    assert_eq!(stage.presentation(), BridgeMetadataPresentation::Draft);
    assert!(stage.errors.borrow().is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_failed_cancel_is_told_and_keeps_the_pane(_cx: &mut TestAppContext) {
    let mut stage = queued_browser().await;
    let error = diagnostic(BridgeErrorCategory::Database, "The queue could not be read");
    stage.importer.failures.lock().unwrap().push_back(error.clone());

    stage.press_and_answer_call(
        "Cancel identification and fail",
        "find-online-cancel",
        "cancel_candidate_identification",
    );

    assert_eq!(*stage.errors.borrow(), [format!("{error}")]);
    assert_eq!(stage.presentation(), BridgeMetadataPresentation::FindOnline);
    stage.finish();
}

/// Retry of an identification that failed asks core, and says why where core could not queue it.
#[gpui::test]
async fn a_failed_retry_of_the_identification_is_told(_cx: &mut TestAppContext) {
    let failure = BridgeCatalogFailure {
        source: BridgeCatalog::MusicBrainz,
        failure: BridgeLookupFailure::Timeout,
    };
    let state = BridgeIdentifyState::Failed {
        run: None,
        failure_lines: Some(BridgeFailureLines {
            all: vec![failure],
            pick_failures: None,
            missing_searches: Vec::new(),
        }),
        narrowed_out_count: 0,
        offers_shared_album: false,
    };
    let mut stage = BrowserStage::open(state, BridgeCandidateCards { groups: Vec::new() }).await;
    let error = diagnostic(BridgeErrorCategory::Database, "The queue could not be written");
    stage.importer.failures.lock().unwrap().push_back(error.clone());

    stage.press_and_answer_call(
        "Press Retry",
        "find-online-retry-failures",
        "rerun_identify_for_candidate",
    );

    assert_eq!(*stage.errors.borrow(), [format!("{error}")]);
    stage.finish();
}
