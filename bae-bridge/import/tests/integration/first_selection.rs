//! How long the import pane takes to show its first value in a fresh
//! library, then the first candidate the person selects, then a second one:
//! the read of each, and the statements, steps and footprints it ran. The
//! library holds 10,000 albums of 10 tracks and one watched folder of 1,000
//! identified candidates. `scripts/perf.sh run first-selection` runs it.
//! It prints the time of the first value and of each selection, and their
//! statements, steps and footprints, as costs.
//!
//! The counts take every app read on the library's store, so no service starts
//! on the library and its transfers are closed: the pane's four queries run
//! straight over the store.

use bae_app_base::{
    FixtureAlbum, FixtureCandidate, FixtureCandidateState, FixtureTracks, FixtureWatchedFolder,
    LibraryFixture,
};
use bae_bridge_import::ImportServices;
use bae_import::CandidateKey;
use std::time::{Duration, Instant};

const ALBUMS: usize = 10_000;
const TRACKS_PER_ALBUM: usize = 10;
const ARTISTS: usize = 1_000;
const CANDIDATES: usize = 1_000;

/// How long the pane may take to show a candidate.
const SETTLE: Duration = Duration::from_secs(120);

fn fixture(root: &std::path::Path) -> LibraryFixture {
    let albums = (0..ALBUMS)
        .map(|album| FixtureAlbum {
            title: format!("Album {album:05}"),
            artists: vec![format!("Artist {:04}", album % ARTISTS)],
            tracks: FixtureTracks::OneDisc(
                (0..TRACKS_PER_ALBUM).map(|track| format!("Track {track:02}")).collect(),
            ),
            cover: None,
        })
        .collect();
    let candidates = (0..CANDIDATES)
        .map(|candidate| FixtureCandidate {
            folder: format!("Folder {candidate:04}"),
            tracks: vec!["01.flac".to_string()],
            state: FixtureCandidateState::Identified,
        })
        .collect();
    LibraryFixture {
        albums,
        releases: Vec::new(),
        watched_folders: vec![FixtureWatchedFolder {
            path: root.to_string_lossy().into_owned(),
            candidates,
        }],
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
        track_seconds: 1,
    }
}

pub(crate) async fn the_import_pane_first_selection() {
    let temp = bae_util::test_files::TestFolder::new();
    let library = temp.create_folder("library");
    let test_library = bae_app_base::test_libraries::open_test_library(&library).await;
    let root = temp.path().join("watched");
    test_library.manager().write_fixture(&fixture(&root)).await.expect("write the fixture");
    // The transfer queues' workers read the store on their own. Writing the
    // fixture needs the open library, so they are ended after it.
    test_library.transfers().close().await;

    let store = test_library.store();
    let work = store.track_work_for_test().await.unwrap();
    work.take();
    let started = Instant::now();
    let mut pane = ImportServices::subscribe_import_candidate_head_query_for_test(store);
    let mut summary = ImportServices::subscribe_import_candidate_summary_query_for_test(store);
    let mut tracks = ImportServices::subscribe_import_candidate_tracks_query_for_test(store);
    let mut filed_album =
        ImportServices::subscribe_import_candidate_filed_album_query_for_test(store);
    tokio::time::timeout(SETTLE, async {
        pane.next_inline().await.expect("the pane's head query runs");
        summary.next_inline().await.expect("the pane's summary query runs");
        tracks.next_inline().await.expect("the pane's track table query runs");
        filed_album.next_inline().await.expect("the pane's filed album query runs");
    })
    .await
    .expect("the pane's first read");
    report("first_selection.import_pane.open", started.elapsed(), &work.take());

    for (metric, candidate) in [("first", 0), ("second", 1)] {
        let key = CandidateKey::folder(&root.join(format!("Folder {candidate:04}")));
        work.take();
        let started = Instant::now();
        pane.requests().set(Some(key.clone())).unwrap();
        summary.requests().set(Some(key.clone())).unwrap();
        tracks.requests().set(Some(key.clone())).unwrap();
        filed_album.requests().set(Some(key.clone())).unwrap();
        tokio::time::timeout(SETTLE, async {
            tokio::join!(
                shown(&mut pane, &key),
                shown(&mut summary, &key),
                shown(&mut tracks, &key),
                shown(&mut filed_album, &key)
            );
        })
        .await
        .unwrap_or_else(|_| panic!("the pane did not show candidate {candidate} in {SETTLE:?}"));
        let metric = format!("first_selection.import_pane.{metric}");
        report(&metric, started.elapsed(), &work.take());
    }

    test_library.manager().close().await.unwrap();
}

/// Read `query` until it returns a value for `key`.
async fn shown<Value: Clone + PartialEq + Send + 'static>(
    query: &mut coven::ReconfigurableLiveQuery<
        Option<CandidateKey>,
        Option<Value>,
        bae_import::ImportError,
    >,
    key: &CandidateKey,
) {
    loop {
        let event = query.next_inline().await.expect("the pane's query runs");
        if event.request.as_ref() == Some(key) && event.result.expect("the pane reads").is_some() {
            return;
        }
    }
}

/// Report `metric`, work that took `elapsed` and did `counts`.
fn report(metric: &str, elapsed: Duration, counts: &coven::WorkCounts) {
    let report = bae_store::test_fixtures::window_cost::report_cost;
    report(metric, elapsed.as_secs_f64() * 1_000.0, "ms");
    report(&format!("{metric}.app_read_statements"), counts.app_read_statements as f64, "count");
    report(&format!("{metric}.app_read_steps"), counts.app_read_steps as f64, "count");
    report(&format!("{metric}.footprints_built"), counts.footprints_built as f64, "count");
    report(&format!("{metric}.footprint_sources"), counts.footprint_size.sources as f64, "count");
    report(&format!("{metric}.footprint_cores"), counts.footprint_size.cores as f64, "count");
    report(&format!("{metric}.footprint_edges"), counts.footprint_size.edges as f64, "count");
    report(
        &format!("{metric}.footprint_time"),
        counts.footprint_time.as_secs_f64() * 1_000.0,
        "ms",
    );
}
