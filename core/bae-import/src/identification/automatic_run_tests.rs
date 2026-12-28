//! One automatic run end to end: a candidate nobody selected acquires a
//! verdict.

use crate::identification::tests::*;
use bae_catalogs::test_releases::mb_release_json;

/// The whole point of the task: nothing is selected, no view is open, and the
/// candidate still ends up with a stored verdict that is auto-importable.
///
/// The provider answers the disc-ID lookup with exactly one release listing as
/// many tracks as the fixture holds, so every clause of the auto-import check is
/// exercised for real: one match, counts agreeing.
#[tokio::test(flavor = "multi_thread")]
async fn a_candidate_nobody_selected_acquires_a_verdict() {
    let fixture = Fixture::new("acquires-verdict").await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    fixture.provider.route(
        "/discid/",
        200,
        discid_json("mb-auto-1", "rg-auto-1", &[probed / 2, probed - probed / 2]),
    );
    fixture.provider.route(
        "/release/mb-auto-1?",
        200,
        mb_release_json("mb-auto-1", "rg-auto-1", &[probed / 2, probed - probed / 2]),
    );
    fixture.scan(1).await;

    // Nobody asks: it is identified because it was found.
    fixture.drain_automatic().await;

    let row = fixture.stored_for(&dir).await.expect("a verdict is stored");
    assert_eq!(
        row.candidate_key,
        crate::CandidateKey::folder(&dir),
        "the row names where the candidate was last seen"
    );
    assert_eq!(fixture.judgement_for(&dir).await, (true, None), "one match, counts agreeing");
}
