use bae_bridge_playback::{BridgePlaybackDiagnostic, BridgePlaybackErrorReason};
use bae_bridge_shared::{
    BridgeEntityKind, BridgeError, BridgeErrorCategory as Category, BridgeLookupFailure,
    BridgeOpenError,
};

use super::{
    strings, BridgeErrorDetails, BridgeText, DisplayError, LocalizedFailure, PlaybackFailureWords,
};

fn diagnostic(category: Category, detail: &str) -> BridgeError {
    BridgeError::Diagnostic { category, detail: detail.into() }
}

#[test]
fn diagnostic_renders_category_line() {
    let strings = strings("en-US");
    let error = diagnostic(Category::Database, "no such table: albums");
    let displayed = DisplayError::from_error(&error, &strings).expect("database error");
    assert_eq!(displayed.line, Category::Database.text(&strings));
    assert!(!displayed.line.contains("BridgeError"));
    assert!(!displayed.line.contains("no such table"));
    assert_eq!(displayed.detail.as_deref(), Some("no such table: albums"));
}

#[test]
fn unreadable_installation_names_its_library() {
    let unreadable = diagnostic(
        Category::UnfinishedInstallationUnreadable { library_id: "lib-1".into() },
        "invalid store settings",
    );
    assert_eq!(unreadable.unreadable_installation_library_id(), Some("lib-1"));
    assert_eq!(diagnostic(Category::Config, "no join").unreadable_installation_library_id(), None);
    assert_eq!(BridgeError::Cancelled.unreadable_installation_library_id(), None);
}

#[test]
fn back_off_line_names_the_wait() {
    let strings = strings("en-US");
    let line = Category::AirPlayBackOff { receiver: "Kitchen".into(), seconds: 30 }.text(&strings);
    assert!(line.starts_with("Kitchen"));
    assert!(line.contains("30 seconds"), "{line}");
    assert!(!line.contains(['%', '{']));
}

#[test]
fn repeated_detail_is_not_shown() {
    let error = diagnostic(
        Category::FilesAlreadyImported,
        "this device already imported these files, as release r1",
    );
    let strings = strings("en-US");
    let displayed = error.display_error(&strings).expect("import error");
    assert_eq!(displayed.line, Category::FilesAlreadyImported.text(&strings));
    assert!(displayed.detail.is_none());
    assert_eq!(displayed.detail_summary(), None);
}

#[test]
fn retry_follows_core() {
    let strings = strings("en-US");
    let transient = diagnostic(Category::DatabaseBusy, "database locked");
    let permanent = diagnostic(Category::DatabaseDamaged, "bad page");
    assert!(transient.display_error(&strings).expect("busy").offers_retry);
    let damaged = permanent.display_error(&strings).expect("damaged");
    assert!(!damaged.offers_retry);
    assert!(!damaged.adding_context("Save failed", &strings).offers_retry);
    assert!(DisplayError::new("Could not load the image".into()).offers_retry);
}

#[test]
fn not_found_renders_entity_line() {
    let strings = strings("en-US");
    let error = BridgeError::NotFound { entity: BridgeEntityKind::Library, id: "library-1".into() };
    let displayed = DisplayError::from_error(&error, &strings).expect("missing library");
    assert_eq!(displayed.line, BridgeEntityKind::Library.text(&strings));
    assert!(!displayed.line.contains("BridgeError"));
    assert_eq!(displayed.detail, None);
}

#[test]
fn cancelled_produces_nothing() {
    let strings = strings("en-US");
    assert_eq!(DisplayError::from_error(&BridgeError::Cancelled, &strings), None);
    assert_eq!(BridgeError::Cancelled.localized_line(&strings), None);
    assert_eq!(BridgeError::ShuttingDown.display_error(&strings), None);
}

#[test]
fn rust_task_cancellation_produces_nothing() {
    let runtime = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
    runtime.block_on(async {
        #[expect(
            clippy::disallowed_methods,
            reason = "the test joins the aborted task to read its JoinError"
        )]
        let task = tokio::spawn(std::future::pending::<()>());
        task.abort();
        let cancelled = task.await.expect_err("task was cancelled");
        assert_eq!(DisplayError::from_error(&cancelled, &strings("en-US")), None);
    });
}

#[test]
fn rust_error_passes_through() {
    let error = std::io::Error::other("Couldn't read the file");
    let displayed = DisplayError::from_error(&error, &strings("en-US")).expect("file error");
    assert_eq!(displayed.line, "Couldn't read the file");
    assert_eq!(displayed.detail, None);
}

#[test]
fn localized_description_is_core_line() {
    let strings = strings("en-US");
    let failure = diagnostic(Category::Network, "connection reset");
    let displayed = DisplayError::from_error(&failure, &strings).expect("network error");
    assert_eq!(displayed.line, Category::Network.text(&strings));
    assert!(!displayed.line.contains("BridgeError"));
    assert!(!displayed.line.contains("connection reset"));

    let counted = Category::MetadataTrackCount { folder_tracks: 9, release_tracks: 10 };
    let failure = diagnostic(counted.clone(), "track count");
    let displayed = DisplayError::from_error(&failure, &strings).expect("count error");
    assert_eq!(displayed.line, "Tracks in the folder: 9, on this release: 10");
    assert_eq!(displayed.line, counted.text(&strings));
}

#[test]
fn context_preserves_typed_error() {
    let strings = strings("en-US");
    let error = diagnostic(Category::Network, "connection reset")
        .display_error(&strings)
        .expect("network error");
    let contextual = error.clone().adding_context("Downloads (/Volumes/Music)", &strings);
    assert_eq!(contextual.line, format!("Downloads (/Volumes/Music): {}", error.line));
    assert_eq!(contextual.detail.as_deref(), Some("connection reset"));
    assert_eq!(contextual.offers_retry, error.offers_retry);
}

#[test]
fn detail_summary_is_the_concrete_fault() {
    let error = diagnostic(Category::Internal, "sync cycle: pull Store commits: database: retained Merge replay has an unresolved foreign-key dependency");
    let displayed = error.display_error(&strings("en-US")).expect("internal error");
    let summary = displayed.detail_summary().expect("summary");
    assert!(summary.starts_with("sync cycle: pull Store commits"));
    assert!(summary.ends_with("unresolved foreign-key dependency"));
    assert_ne!(displayed.line, summary);
}

#[test]
fn detail_summary_is_bounded_to_one_line() {
    let strings = strings("en-US");
    let multiline = diagnostic(Category::Database, "no such table: albums\nbacktrace:\n  frame 0");
    assert_eq!(
        multiline.display_error(&strings).expect("database error").detail_summary().as_deref(),
        Some("no such table: albums")
    );
    let long = "context ".repeat(60) + "end";
    let displayed =
        diagnostic(Category::Database, &long).display_error(&strings).expect("database error");
    let summary = displayed.detail_summary().expect("summary");
    assert_eq!(summary.chars().count(), 181);
    assert!(summary.ends_with('…'));
    assert_eq!(displayed.detail, Some(long));
}

#[test]
fn no_detail_no_summary() {
    let strings = strings("en-US");
    let not_found = BridgeError::NotFound { entity: BridgeEntityKind::Library, id: "a".into() };
    assert_eq!(not_found.display_error(&strings).expect("missing library").detail_summary(), None);
    assert_eq!(
        diagnostic(Category::Internal, "  \n ")
            .display_error(&strings)
            .expect("internal error")
            .detail_summary(),
        None
    );
}

#[test]
fn long_diagnostic_excerpt() {
    let detail = "opening context ".repeat(40) + "terminal context";
    let displayed = diagnostic(Category::Database, &detail)
        .display_error(&strings("en-US"))
        .expect("database error");
    let excerpt = displayed.detail_excerpt().expect("excerpt");
    assert!(excerpt.starts_with("opening context"));
    assert_eq!(excerpt.chars().count(), 401);
    assert!(excerpt.ends_with('…'));
    assert_eq!(displayed.detail, Some(detail));
}

#[test]
fn person_lookup_line_names_the_person() {
    let error = diagnostic(
        Category::PersonLookupFailed { person: "Test Person".into() },
        "Test Person's data could not be fetched: Wikipedia could not be asked",
    );
    let displayed = error.display_error(&strings("en-US")).expect("lookup error");
    assert!(displayed.line.contains("Test Person"));
    assert!(!displayed.line.contains("%@"));
    assert!(displayed.detail.expect("detail").contains("Wikipedia"));
}

#[test]
fn unreadable_catalog_answer_line_names_the_catalog() {
    let error = diagnostic(
        Category::CatalogAnswerUnreadable { catalog: "MusicBrainz".into() },
        "MusicBrainz API error: missing field `title`",
    );
    let displayed = error.display_error(&strings("en-US")).expect("unreadable answer");
    assert_eq!(displayed.line, "MusicBrainz sent an answer bae cannot read.");
    assert!(displayed.detail.expect("detail").contains("missing field"));
    assert!(!displayed.offers_retry);
}

#[test]
fn catalog_lookup_line_names_the_catalog() {
    let error = diagnostic(
        Category::CatalogLookupFailed {
            catalog: "Cover Art Archive".into(),
            failure: BridgeLookupFailure::Network,
        },
        "Cover Art Archive request failed: dns error",
    );
    let displayed = error.display_error(&strings("en-US")).expect("lookup error");
    assert_eq!(displayed.line, "Could not reach Cover Art Archive.");
    assert!(displayed.detail.expect("detail").contains("dns error"));
    assert!(displayed.offers_retry);
}

#[test]
fn playback_diagnostic_shows_as_its_diagnostic_does() {
    let strings = strings("en-US");
    let error = diagnostic(Category::Internal, "service stopped");
    let open = BridgeOpenError::Failed { error: error.clone() };
    let playback = BridgePlaybackErrorReason::Diagnostic {
        failure: BridgePlaybackDiagnostic::Internal,
        detail: "service stopped".into(),
    };
    assert_eq!(DisplayError::from_error(&open, &strings), error.display_error(&strings));
    assert_eq!(Some(playback.display_error(&strings)), error.display_error(&strings));
}
