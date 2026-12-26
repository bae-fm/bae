use super::*;
use bae_util::test_channels::HANG_GUARD;

/// A follow whose store closes hears why and then ends, reporting no bug:
/// its task stops instead of reading the closed store again and again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_follow_ends_once_its_store_closes() {
    let directory = bae_util::test_files::TestFolder::new();
    let db = bae_store::Store::new_test(
        crate::TEST_SCHEMA,
        directory.path(),
        std::sync::Arc::new(coven::SystemClock),
    )
    .await;
    let (heard, mut reports) = tokio::sync::mpsc::unbounded_channel();
    let mut follow = LibraryFollow::new(
        crate::tables::subscribe_playback_track_infos(&db, Vec::new()),
        Vec::new(),
        "read the tracks' sides for playback",
        &bae_diagnostics::Diagnostics::noop()
            .reporting_bugs_to(std::sync::Arc::new(HeardBugs(heard))),
        db.undelivered_changes(),
    );

    db.close().await.unwrap();

    follow_ends(&mut follow).await;
    assert_eq!(reports.try_recv().ok(), None, "closing the store is no bug");
}

/// Wait for `follow`'s task to end, seen as its reads closing: the task
/// holds their sender until it ends.
async fn follow_ends<Request, Value>(follow: &mut LibraryFollow<Request, Value>) {
    while tokio::time::timeout(HANG_GUARD, follow.reads.recv())
        .await
        .expect("the follow's task ends")
        .is_some()
    {}
}

/// Pointing a follow whose query ended at another request reads nothing,
/// and leaves the service that holds it running.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ended_follow_takes_a_new_request() {
    let directory = bae_util::test_files::TestFolder::new();
    let db = bae_store::Store::new_test(
        crate::TEST_SCHEMA,
        directory.path(),
        std::sync::Arc::new(coven::SystemClock),
    )
    .await;
    let mut follow = LibraryFollow::new(
        crate::tables::subscribe_playback_track_infos(&db, Vec::new()),
        Vec::new(),
        "read the tracks' sides for playback",
        &bae_diagnostics::Diagnostics::noop(),
        db.undelivered_changes(),
    );
    db.close().await.unwrap();
    follow_ends(&mut follow).await;

    follow.follow(vec!["another track".to_string()]);

    assert_eq!(follow.request, vec!["another track".to_string()]);
}

/// Sends the operation of each bug reported, for a test to wait on.
struct HeardBugs(tokio::sync::mpsc::UnboundedSender<(String, String)>);

impl bae_diagnostics::BugReporter for HeardBugs {
    fn report(&self, operation: &str, detail: &str, _: &bae_diagnostics::ErrorFields) {
        self.0
            .send((operation.to_string(), detail.to_string()))
            .expect("the test hears the report");
    }

    fn report_private(
        &self,
        operation: &'static str,
        detail: &str,
        fields: &bae_diagnostics::ErrorFields,
    ) {
        self.report(operation, detail, fields);
    }

    fn report_panic(&self, operation: &str, panic: bae_diagnostics::PanicDetails<'_>) {
        self.report(operation, &panic.upload_description(), &Default::default());
    }
}

/// A read that fails while its store is open is a bug, reported through
/// diagnostics: playback learns of a deleted track only from these reads.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_read_is_reported_as_a_bug() {
    let directory = bae_util::test_files::TestFolder::new();
    let db = bae_store::Store::new_test(
        crate::TEST_SCHEMA,
        directory.path(),
        std::sync::Arc::new(coven::SystemClock),
    )
    .await;
    let (heard, mut reports) = tokio::sync::mpsc::unbounded_channel();
    let diagnostics = bae_diagnostics::Diagnostics::noop()
        .reporting_bugs_to(std::sync::Arc::new(HeardBugs(heard)));
    // The request's reads fail as they are made, so the query's run fails.
    let query = db.subscribe_reconfigurable(Vec::<String>::new(), |_| {
        let failed = bae_store::DbError::unreadable("the test's request", "no_such_table");
        Err::<coven::Maybe<(), coven::CovenRead<(), ()>>, _>(failed)
    });
    let _follow = LibraryFollow::new(
        query,
        Vec::new(),
        "read the missing table for playback",
        &diagnostics,
        db.undelivered_changes(),
    );

    let (operation, detail) = tokio::time::timeout(HANG_GUARD, reports.recv())
        .await
        .expect("the failed read is reported")
        .expect("the reporter stays open");
    assert_eq!(operation, "read the missing table for playback");
    assert!(detail.contains("no_such_table"), "{detail}");
    db.close().await.unwrap();
}

/// A store that failed on an earlier bug repeats it to every read as
/// `StoreFailed`; coven reported that bug as it happened, so the follow's
/// read reports it no more. Another failed read is reported.
#[test]
fn a_store_failed_on_an_earlier_bug_is_not_reported_again() {
    let reporter = std::sync::Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(reporter.clone());
    let bug = coven::task::Bug::new("authorize a statement", "boom");

    failed_read(
        &diagnostics,
        "read the tracks for playback",
        &Vec::<String>::new(),
        &bae_store::DbError::from(coven::DbError::StoreFailed(bug)),
    );
    assert_eq!(reporter.reports(), Vec::new());

    failed_read(
        &diagnostics,
        "read the tracks for playback",
        &Vec::<String>::new(),
        &bae_store::DbError::from(coven::DbError::StatementFailed),
    );
    assert_eq!(reporter.reports().len(), 1);
}

/// A run's bug comes back to the follow, which awaits the query. A run
/// that panicked was reported by the panic hook, so the follow doesn't
/// report it again; a bug coven found without a panic, the follow reports
/// once.
#[test]
fn a_run_s_bug_is_reported_once() {
    let reporter = std::sync::Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(reporter.clone());
    let read = |bug| {
        failed_read(
            &diagnostics,
            "read the tracks for playback",
            &Vec::<String>::new(),
            &bae_store::DbError::from(coven::DbError::Bug(bug)),
        )
    };

    read(bae_diagnostics::test_panic::bug("live query", "a run broke"));
    assert_eq!(reporter.reports(), Vec::new());

    read(coven::task::Bug::new("live query", "a run's state was half-changed"));
    let reports = reporter.reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(reports[0].1.contains("a run's state was half-changed"), "{reports:?}");
}
