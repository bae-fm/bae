//! Identification in the import pane: the way to the Discogs key, and the picked candidate's
//! cover.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    theme::AccentChoice, BridgeAlbumLine, BridgeCandidateDraftSummary, BridgeCoverChoice,
    BridgeCoverImageSource, BridgeCoverSelection, BridgeImageRef, BridgeLibraryImageType,
    BridgePressingFacts, BridgePressingOffers, BridgeRawPressingEdit, BridgeRawReleaseEdit,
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
    two_pressings, FIRST, FIRST_DETAILS, FIRST_RETRY, SECOND, SECOND_DETAILS, SELECT,
};
use crate::{
    component_window::{dark_theme, ComponentWindow},
    selection_observation::Test,
    test_strings::english,
};
use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeCatalogApplyStep, BridgeError, BridgeErrorCategory, BridgeIdentifyState,
    BridgeMetadataPresentation, BridgeNeedsYouReason, BridgeSideHeading,
};
use bae_gpui_components::ProgressStep;
use bae_gpui_work_budgets::pressing_answer;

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

fn cover() -> BridgeCoverChoice {
    BridgeCoverChoice {
        selection: BridgeCoverSelection::ReleaseImage { file_id: "front".into() },
        image: BridgeCoverImageSource::Library {
            image: BridgeImageRef {
                id: "front".into(),
                version: "1".into(),
                image_type: BridgeLibraryImageType::Cover,
            },
        },
    }
}

fn summary_with_cover() -> BridgeCandidateDraftSummary {
    BridgeCandidateDraftSummary {
        picked_library_status: None,
        metadata_draft: BridgeRawReleaseEdit {
            album_title: "Album Title".into(),
            album_year: String::new(),
            pressing: BridgeRawPressingEdit {
                year: String::new(),
                labels: Vec::new(),
                barcodes: Vec::new(),
                facts: BridgePressingFacts {
                    area: None,
                    media: Vec::new(),
                    status: None,
                    packaging: None,
                    discogs_details: Vec::new(),
                },
                media_is_empty: true,
                discogs_details_are_empty: true,
            },
        },
        album_line: BridgeAlbumLine::TitleAlone { title: "Album Title".into() },
        pressing_offers: BridgePressingOffers { media: Vec::new(), discogs_details: Vec::new() },
        release_lines: None,
        metadata_draft_is_blank: false,
        metadata_provenance: None,
        release_link: None,
        cover: Some(cover()),
        has_cover_files: true,
        source_audio: None,
        track_count: 0,
        untitled_track_count: 0,
        records: None,
    }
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
        let shown = summary.cover.as_ref().unwrap();
        assert_eq!(shown.selection, cover().selection);
        assert_eq!(shown.image, cover().image);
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
    BridgeError::Diagnostic { category, detail: detail.into() }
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

    let words = english().message(&ProgressStep::catalog(step).message).into_owned();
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
async fn a_pick_commits_the_focused_field_before_it_writes(_cx: &mut TestAppContext) {
    let mut stage = matching_browser().await;
    stage.window.app.host.line.hold("end_editing");

    stage.press("Press a row", FIRST);

    assert_eq!(stage.calls("end_editing").len(), 1);
    assert!(stage.picks_asked().is_empty(), "the field is stored first");

    stage.window.app.host.line.release("end_editing");
    stage.window.app.settle().unwrap();
    assert_eq!(stage.picks_asked().len(), 1);
    stage.finish();
}

#[gpui::test]
async fn failed_read_keeps_its_error_on_the_release(_cx: &mut TestAppContext) {
    let error = diagnostic(BridgeErrorCategory::Import, "Provider returned 500");
    let mut stage = failed_pick(error).await;

    assert!(stage.has(FIRST_RETRY), "the row offers the retry");
    assert!(!stage.has("find-online-failure"), "the pane states no failure");
    assert!(stage.errors.borrow().is_empty(), "the person is told on the row alone");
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

#[gpui::test]
async fn an_internal_failure_detail_adding_to_its_line_is_kept(_cx: &mut TestAppContext) {
    keeps_detail(BridgeErrorCategory::Internal).await;
}

#[gpui::test]
async fn a_database_failure_detail_adding_to_its_line_is_kept(_cx: &mut TestAppContext) {
    keeps_detail(BridgeErrorCategory::Database).await;
}

#[gpui::test]
async fn a_config_failure_detail_adding_to_its_line_is_kept(_cx: &mut TestAppContext) {
    keeps_detail(BridgeErrorCategory::Config).await;
}

#[gpui::test]
async fn an_import_data_failure_detail_adding_to_its_line_is_kept(_cx: &mut TestAppContext) {
    keeps_detail(BridgeErrorCategory::ImportData).await;
}

#[gpui::test]
async fn an_import_failure_detail_adding_to_its_line_is_kept(_cx: &mut TestAppContext) {
    keeps_detail(BridgeErrorCategory::Import).await;
}

#[gpui::test]
async fn failure_line_saying_it_all_has_no_diagnostic(_cx: &mut TestAppContext) {
    let tied = BridgeErrorCategory::TiedMediums {
        sides: vec![BridgeSideHeading::Disc { disc: 2 }, BridgeSideHeading::Disc { disc: 4 }],
    };
    let detail =
        "the release's [Disc { disc: 2 }, Disc { disc: 4 }] fit the folder's audio equally";
    let mut stage = failed_pick(diagnostic(tied, detail)).await;

    let line = stage.failure_line();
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
