//! Each album link's wait on a busy MusicBrainz, as the candidate's pane reads
//! it.

use crate::identification::tests::live_until;
use crate::tables::ImportTables;
use crate::{CandidateKey, CatalogSessions, ReleaseReads};
use bae_diagnostics::{Diagnostics, RecordingBugReporter};
use bae_store::DbError;
use std::sync::Arc;

struct Library {
    reads: ReleaseReads,
    tables: ImportTables,
    sessions: CatalogSessions,
    bugs: Arc<RecordingBugReporter>,
    directory: bae_util::test_files::TestFolder,
}

async fn library() -> Library {
    let (sessions, db, directory) =
        bae_import_base::test_fixtures::test_sessions_over(crate::TEST_SCHEMA).await;
    let (tables, bugs) = (ImportTables::new(db), Arc::new(RecordingBugReporter::default()));
    let reads = ReleaseReads::new(
        tables.clone(),
        sessions.clone(),
        Diagnostics::noop().reporting_bugs_to(bugs.clone()),
        crate::release_reads::test_tasks(),
    );
    Library { reads, tables, sessions, bugs, directory }
}

/// A link whose wait the store doesn't delete as the link ends stops saying
/// that it waits once the store works.
#[tokio::test]
async fn a_link_s_wait_ends_once_the_store_works() {
    let Library { reads, tables, sessions, bugs, directory } = library().await;
    let (key, work) = (CandidateKey::test("k"), sessions.new_work());
    let mut pane = tables.subscribe_candidate_runtime(&key);

    let waits = async {
        tables.set_album_link_waiting(&key, work.number(), true).await?;
        ImportTables::refuse_album_link_wait_ends_for_test(directory.path()).await;
        Ok::<_, DbError>(())
    };
    reads.during_album_link(&key, work, waits).await.expect_err("the wait is not deleted");
    bugs.reported_about("planted: no wait ends").await;
    live_until(&mut pane, |view| view.musicbrainz_busy).await;

    ImportTables::take_album_link_wait_ends_for_test(directory.path()).await;
    live_until(&mut pane, |view| !view.musicbrainz_busy).await;
    assert_eq!(bugs.reports().len(), 1, "{:?}", bugs.reports());
}

/// A candidate with two links that wait goes on waiting until both end.
#[tokio::test]
async fn a_candidate_waits_while_one_of_its_links_does() {
    let Library { reads, tables, sessions, bugs: _, directory: _directory } = library().await;
    let (key, first, second) = (CandidateKey::test("k"), sessions.new_work(), sessions.new_work());
    let mut pane = tables.subscribe_candidate_runtime(&key);
    tables.set_album_link_waiting(&key, second.number(), true).await.unwrap();

    let waits = tables.set_album_link_waiting(&key, first.number(), true);
    reads.during_album_link(&key, first, waits).await.unwrap();
    live_until(&mut pane, |view| view.musicbrainz_busy).await;

    reads.during_album_link(&key, second, async { Ok::<_, DbError>(()) }).await.unwrap();
    live_until(&mut pane, |view| !view.musicbrainz_busy).await;
}
