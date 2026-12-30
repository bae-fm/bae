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

/// A source that answers MusicBrainz's lookup of the fixture's disc with the
/// release `release_id`, and the read of that release, with `lengths`.
fn route_release(host: &bae_util::test_host::FakeHost, release_id: &str, lengths: &[u64]) {
    host.route("/discid/", 200, discid_json(release_id, "rg-mirrored", lengths));
    host.route(
        &format!("/release/{release_id}?"),
        200,
        mb_release_json(release_id, "rg-mirrored", lengths),
    );
    host.route("/release-group/rg-mirrored?", 200, r#"{"id":"rg-mirrored","title":"Album"}"#);
}

/// A folder that the mirror has asks musicbrainz.org nothing.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_of_a_folder_in_the_mirror_asks_musicbrainz_org_nothing() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let fixture = Fixture::mirrored(&mirror).await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    route_release(&mirror, "mb-mirrored", &[probed / 2, probed - probed / 2]);
    fixture.scan(1).await;

    fixture.drain_automatic().await;

    assert_eq!(fixture.judgement_for(&dir).await, (true, None), "one match, counts agreeing");
    assert_eq!(fixture.provider.count_containing("/ws/2/"), 0, "{:?}", fixture.provider.requests());
    assert_eq!(mirror.count_containing("/discid/"), 1);
}

/// A folder that only musicbrainz.org has is found there once the mirror found
/// nothing, and its release is read there.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_finds_a_folder_that_only_musicbrainz_org_has() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    // What the mirror answers of what it does not have: no release by the title
    // or the words, and no page under an id.
    mirror.route("/ws/2/release?query", 200, r#"{"releases":[]}"#);
    mirror.route("/database/search", 200, r#"{"results":[]}"#);
    mirror.route("/ws/2/", 404, r#"{"error":"Not Found"}"#);
    let fixture = Fixture::mirrored(&mirror).await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    route_release(&fixture.provider, "mb-official", &[probed / 2, probed - probed / 2]);
    fixture.scan(1).await;

    fixture.drain_automatic().await;

    assert_eq!(
        fixture.judgement_for(&dir).await,
        (true, None),
        "one match, counts agreeing: asked {:?} and {:?}",
        mirror.requests(),
        fixture.provider.requests()
    );
    assert_eq!(mirror.count_containing("/discid/"), 1);
    assert_eq!(fixture.provider.count_containing("/discid/"), 1);
}
