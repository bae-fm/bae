//! What a candidate's identification shows while MusicBrainz turns everyone
//! away: that MusicBrainz is busy, on its row and its pane, until it answers
//! or the identification is cancelled.

use crate::identification::tests::*;
use crate::triage::{TriageRowStatus, TriageStateLine};
use bae_catalogs::test_releases::mb_release_json;
use bae_util::test_channels::HANG_GUARD;

/// The request for the releases that list the candidate's disc ID.
const DISC_ID: &str = "/discid/";

/// A candidate whose disc ID MusicBrainz refuses as too busy for everyone.
async fn refused_candidate(fixture: &Fixture) -> crate::CandidateKey {
    let dir = fixture.disc_id_candidate("Album");
    fixture.provider.reroute_with_headers(
        DISC_ID,
        503,
        "x-ratelimit-zone: global\r\nretry-after: 1\r\n",
    );
    crate::CandidateKey::folder(&dir)
}

/// Return once the list's row for `key` says MusicBrainz is busy, or once it
/// no longer does, as `busy` says.
pub(super) async fn await_row(fixture: &Fixture, key: &crate::CandidateKey, busy: bool) {
    let line = Some(TriageRowStatus::Line { line: TriageStateLine::MusicBrainzBusy });
    tokio::time::timeout(
        HANG_GUARD,
        fixture.import.wait_for_list(crate::ImportListView::default(), |read| {
            page_rows(read).get(key).is_some_and(|(_, live)| (live.status == line) == busy)
        }),
    )
    .await
    .expect("the row says whether MusicBrainz is busy");
}

/// While the servers turn everyone away, the candidate's row and pane say
/// MusicBrainz is busy, and they stop saying it once MusicBrainz answers.
#[tokio::test(flavor = "multi_thread")]
async fn identification_says_musicbrainz_is_busy_until_it_answers() {
    let fixture = Fixture::new("identification-musicbrainz-busy").await;
    let key = refused_candidate(&fixture).await;
    let probed = fixture.probed_total_ms(&fixture.root.join("Album"));
    fixture.provider.route(
        "/release/mb-busy?",
        200,
        mb_release_json("mb-busy", "rg-busy", &[probed, 0]),
    );
    fixture.provider.hold(DISC_ID);
    fixture.scan(1).await;
    fixture.identification();
    let mut pane = fixture.context.tables.subscribe_candidate_runtime(&key);

    // The first refusal begins the row, and the second goes on with it.
    fixture.provider.wait_for_request(DISC_ID, 1).await;
    fixture.provider.let_one_through();
    fixture.provider.wait_for_request(DISC_ID, 2).await;
    live_until(&mut pane, |view| view.musicbrainz_busy).await;
    await_row(&fixture, &key, true).await;

    fixture.provider.reroute(DISC_ID, 200, discid_json("mb-busy", "rg-busy", &[probed, 0]));
    fixture.provider.let_one_through();
    fixture.provider.wait_for_request(DISC_ID, 3).await;
    fixture.provider.release();
    live_until(&mut pane, |view| !view.musicbrainz_busy).await;
    await_row(&fixture, &key, false).await;

    fixture.drain_automatic().await;
    assert!(fixture.bugs.reports().is_empty(), "{:?}", fixture.bugs.reports());
    fixture.identification().shut_down();
}

/// Cancel ends an identification that waits out a refusal of everyone:
/// nothing more is asked, and nothing says MusicBrainz is busy.
#[tokio::test(flavor = "multi_thread")]
async fn cancelling_ends_an_identification_waiting_on_a_busy_musicbrainz() {
    let fixture = Fixture::new("identification-musicbrainz-cancel").await;
    let key = refused_candidate(&fixture).await;
    // The wait the refusal asks for never passes.
    fixture.hold_request_waits();
    fixture.scan(1).await;
    fixture.identification();
    let mut pane = fixture.context.tables.subscribe_candidate_runtime(&key);
    live_until(&mut pane, |view| view.musicbrainz_busy).await;

    fixture.identification().cancel(vec![key.clone()]).await.unwrap();

    live_until(&mut pane, |view| !view.musicbrainz_busy).await;
    await_row(&fixture, &key, false).await;
    assert_eq!(fixture.identification_status(&key).await, None);
    assert_eq!(fixture.provider.count_containing(DISC_ID), 1, "the request is not sent again");
    fixture.identification().shut_down();
}
