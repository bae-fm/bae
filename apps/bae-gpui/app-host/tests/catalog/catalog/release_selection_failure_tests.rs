use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DisplayError, LookupFailureWords},
    BridgeErrorCategory, BridgeLookupFailure, BridgeSideHeading,
};
use gpui::TestAppContext;

use super::browser_stage::{found, BrowserStage};
use super::*;

const SECOND_RETRY: &str = "pressing:MusicBrainz:hr-1043-mb-retry-button";

impl Stage {
    /// Press the first row, whose read core fails with `error`.
    fn fail_first(&mut self, error: BridgeError) {
        self.importer.outcomes.lock().unwrap().push_back(Err(error));
        self.press_and_answer("Press a row whose read fails", FIRST);
    }

    /// The failure the folder's pick keeps.
    fn failure(&mut self) -> DisplayError {
        let window = self.window.window;
        self.window.app.cx.update(|cx| {
            let pane = window.read(cx).unwrap();
            pane.picks.read(cx).failure(KEY).expect("the pick failed").error.clone()
        })
    }

    fn has(&mut self, id: &'static str) -> bool {
        self.window.input.visual.debug_bounds(id).is_some()
    }

    /// Open the first row's Details and copy its causes.
    fn copy_details(&mut self) -> String {
        self.window.input("Open a failure's details", |input| input.click(FIRST_DETAILS));
        self.window.input("Copy the details", |input| input.click("alert-copy"));
        let copied = self.window.app.cx.update(|cx| cx.read_from_clipboard());
        copied.and_then(|item| item.text()).expect("the details were copied")
    }
}

/// An error core gave the class `category`, with `detail` as its untranslated text.
fn diagnostic(category: BridgeErrorCategory, detail: &str) -> BridgeError {
    BridgeError::Diagnostic { category, detail: detail.into() }
}

#[gpui::test]
async fn row_owns_failure_and_retry(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(two_pressings()).await;

    stage.fail_first(diagnostic(BridgeErrorCategory::Import, "Provider returned 500"));

    let line = stage.failure().line;
    assert_eq!(stage.times_painted(&line), 1);
    assert!(!stage.has(SECOND_RETRY));
    let visual = &mut stage.window.input.visual;
    let retry = visual.debug_bounds(FIRST_RETRY).expect("the first row retries");
    let second = visual.debug_bounds(SECOND).expect("the second row shows");
    assert!(retry.origin.y < second.origin.y, "the failure is the first's");
    stage.press_and_answer("Press Retry", FIRST_RETRY);
    let picks = stage.picks();
    assert_eq!(picks.len(), 2);
    assert_eq!(picks[1], picks[0]);
    stage.window.finish();
}

/// Copy details copies the error's whole detail.
async fn unexpected_details_copy_whole(diagnostic_text: &str) {
    let mut stage = Stage::open(two_pressings()).await;

    stage.fail_first(diagnostic(BridgeErrorCategory::Internal, diagnostic_text));

    let failure = stage.failure();
    assert_eq!(failure.detail.as_deref(), Some(diagnostic_text));
    assert!(failure
        .detail_summary()
        .is_some_and(|line| line.contains("Unsupported artwork input")));
    assert!(!failure.line.is_empty());
    assert_eq!(stage.copy_details(), diagnostic_text);
    stage.window.finish();
}

mod unexpected_details_can_be_copied {
    use super::*;

    #[gpui::test]
    async fn one_line(_cx: &mut TestAppContext) {
        unexpected_details_copy_whole("Unsupported artwork input").await;
    }

    #[gpui::test]
    async fn long_details(_cx: &mut TestAppContext) {
        let context = "Decoder context and image information. ".repeat(30);
        let long = format!("Unsupported artwork input\n{context}Terminal cause");
        unexpected_details_copy_whole(&long).await;
    }
}

/// A failure whose detail core says repeats its line has no detail to show, so its row draws
/// no Details.
#[gpui::test]
async fn failure_line_saying_it_all_has_no_copy_control(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(two_pressings()).await;
    let detail =
        "the release's [Disc { disc: 1 }, Disc { disc: 3 }] fit the folder's audio equally";
    let sides = vec![BridgeSideHeading::Disc { disc: 1 }, BridgeSideHeading::Disc { disc: 3 }];

    stage.fail_first(diagnostic(BridgeErrorCategory::TiedMediums { sides }, detail));

    let failure = stage.failure();
    assert_eq!(failure.detail, None);
    assert!(!failure.line.contains(detail));
    assert_eq!(stage.times_painted(&failure.line), 1);
    assert!(!stage.has(FIRST_DETAILS));
    stage.window.finish();
}

/// A row whose document identification could not read says so, and its Retry identifies again.
#[gpui::test]
async fn unread_row_says_so_and_retries_the_run(_cx: &mut TestAppContext) {
    let mut row = pressings::pressing(pressings::cd());
    row.document_failure = Some(BridgeLookupFailure::Timeout);
    let mut stage = Stage::open(vec![row]).await;
    let line = BridgeLookupFailure::Timeout.unread_document_line(&english());
    assert_eq!(stage.times_painted(&line), 1);

    stage.window.input("Press Retry", |input| input.click(FIRST_RETRY));

    assert_eq!(stage.retried_unread(), 1);
    assert!(stage.picks().is_empty());
    stage.window.finish();
}

/// A browser whose pick of the first row fails with `error`.
async fn browser_failing(error: BridgeError) -> BrowserStage {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.importer.outcomes.lock().unwrap().push_back(Err(error));
    stage.press_and_answer("Press a row whose read fails", FIRST);
    stage
}

#[gpui::test]
async fn failure_does_not_become_pane_error(_cx: &mut TestAppContext) {
    let mut stage =
        browser_failing(diagnostic(BridgeErrorCategory::Import, "Release details unavailable"))
            .await;

    assert!(!stage.has("find-online-failure"));
    assert!(!stage.applying(), "no row waits on a pick");
    assert!(stage.failure_detail().is_some());
    stage.finish();
}

#[gpui::test]
async fn track_count_refusal_states_both_counts(_cx: &mut TestAppContext) {
    let category =
        BridgeErrorCategory::MetadataTrackCount { folder_tracks: 12, release_tracks: 10 };
    let detail = "12 tracks in the folder, 10 on the release";
    let mut stage = browser_failing(diagnostic(category.clone(), detail)).await;

    let line = stage.failure_line();
    assert_eq!(line, category.text(&english()));
    assert!(line.contains("12") && line.contains("10"), "{line}");
    assert_eq!(stage.times_painted(&line), 1, "the row states both counts");
    assert!(!stage.has(FIRST_DETAILS));
    stage.finish();
}

#[gpui::test]
async fn retry_replaces_failure(_cx: &mut TestAppContext) {
    let mut stage = browser_failing(diagnostic(BridgeErrorCategory::Import, "First failure")).await;
    stage.answer_head();
    assert_eq!(stage.failure_detail().as_deref(), Some("First failure"));

    stage.window.app.host.line.hold(SELECT);
    stage.press("Press Retry", FIRST_RETRY);

    assert!(!stage.has(FIRST_RETRY), "the retry takes the failure's place");
    assert!(stage.applying(), "the retry waits on core");
    stage.window.app.host.line.release(SELECT);
    stage.window.app.settle().unwrap();
    assert_eq!(stage.times_painted("Retry"), 0);
    stage.finish();
}

#[gpui::test]
async fn a_late_refusal_of_an_older_pick_shows_no_failure(_cx: &mut TestAppContext) {
    let mut stage = browser_failing(diagnostic(BridgeErrorCategory::Import, "First failure")).await;
    stage.answer_head();
    stage.window.app.host.line.hold(SELECT);
    let refusal = diagnostic(BridgeErrorCategory::Import, "Stale failure");
    stage.importer.outcomes.lock().unwrap().push_back(Err(refusal));
    stage.press("Press Retry", FIRST_RETRY);

    stage.press("Press another row while the retry waits", SECOND);

    assert!(stage.applying(), "the newer pick waits on core");
    assert!(!stage.has(FIRST_RETRY));
    stage.window.app.host.line.release(SELECT);
    stage.window.app.settle().unwrap();
    assert_eq!(stage.failure(), None);
    assert_eq!(*stage.errors.borrow(), Vec::<String>::new());
    stage.finish();
}
