//! The queue's places: a run keeps its place until it has answered, so no more
//! runs go at once than the queue has places.

use super::*;
use crate::identification::musicbrainz_wait_tests::await_row;
use crate::identification::tests::*;
use crate::test_fixtures::PerFolderBarcodeAnalyzer;
use std::path::PathBuf;
use std::sync::Arc;

/// `count` folders named `Album {index}`, each with a barcode of its own, and
/// none identified until a person asks.
async fn folders(fixture: &Fixture, count: usize) -> Vec<PathBuf> {
    fixture.import.register_artwork_analyzer(Arc::new(PerFolderBarcodeAnalyzer));
    let dirs: Vec<PathBuf> = (0..count)
        .map(|index| {
            let dir = fixture.barcode_candidate(&format!("Album {index}"));
            fixture.temp.write(dir.join(format!("notes-{index}.txt")), format!("{index}"));
            dir
        })
        .collect();
    fixture.set_identify_automatically(false).await;
    fixture.scan(count).await;
    dirs
}

async fn assert_status(fixture: &Fixture, dirs: &[PathBuf], status: crate::IdentificationStatus) {
    for dir in dirs {
        fixture
            .await_identification_status(&crate::CandidateKey::folder(dir), status.clone())
            .await;
    }
}

/// A run keeps its place while musicbrainz.org turns everyone away, so at most
/// [`MAX_IN_FLIGHT`] runs go at once however long each one waits.
#[tokio::test(flavor = "multi_thread")]
async fn at_most_four_runs_go_at_once() {
    let fixture = Fixture::new("at-most-four-runs").await;
    let dirs = folders(&fixture, MAX_IN_FLIGHT + 1).await;
    // Every search is turned away as too busy for everyone, and the wait it
    // asks for does not pass.
    fixture.provider.reroute_with_headers(
        "/release?",
        503,
        "x-ratelimit-zone: global\r\nretry-after: 1\r\n",
    );
    fixture.hold_request_waits();

    for dir in &dirs {
        fixture.start_explicit_lookup(dir);
    }
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        fixture.identification().commands_taken_for_test(),
    )
    .await
    .expect("the queue takes the requests");

    let (placed, over) = dirs.split_at(MAX_IN_FLIGHT);
    for dir in placed {
        await_row(&fixture, &crate::CandidateKey::folder(dir), true).await;
    }
    assert_eq!(MAX_IN_FLIGHT, 4);
    assert_status(&fixture, placed, crate::IdentificationStatus::Running).await;
    assert_status(&fixture, over, crate::IdentificationStatus::Queued).await;
    fixture.identification().cancel_all().await.unwrap();
}
