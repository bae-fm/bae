use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeErrorCategory, BridgeListRows, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::album_search_rows;
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};
use gpui::TestAppContext;

/// A page of another list's rows fails the search as a reported bug.
#[gpui::test]
async fn other_rows(_cx: &mut TestAppContext) {
    let page = PulledValues::new(
        || async { Ok(BridgeListRows::History { rows: Vec::new() }) },
        || async { Ok(()) },
    );
    let bugs = Arc::new(RecordingBugReporter::default());

    let answer = album_search_rows(page, BugReports::new(bugs.clone())).next().await;

    assert!(matches!(
        answer,
        Err(BridgeError::Diagnostic { category: BridgeErrorCategory::Internal, .. })
    ));
    let operations: Vec<_> = bugs.reports().into_iter().map(|(operation, _)| operation).collect();
    assert_eq!(operations, ["Read the album search"]);
}
