//! What a pick tells while MusicBrainz refuses its read of the release: that
//! MusicBrainz is busy while the servers turn everyone away, and the read
//! again once they answer.

use crate::handle::tests::{picked_stored_candidate_with, shut_down, StoredCandidate};
use crate::{CatalogApplyStep, CatalogApplySteps};
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_host::FakeHost;
use std::sync::Arc;

/// The request for the picked release's own document.
const RELEASE: &str = "release/release-1";

#[tokio::test(flavor = "multi_thread")]
async fn a_pick_says_musicbrainz_is_busy_while_a_row_of_refusals_lasts() {
    let host = FakeHost::start().await;
    // Each wait between requests passes as it is armed.
    let waits =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let http = bae_util::http::Http::for_test()
        .serve("musicbrainz.org", host.base_url())
        .serve("coverartarchive.org", host.base_url())
        .on_clock(waits);
    let release = bae_catalogs::musicbrainz::MbReleaseResponse {
        media: vec![bae_catalogs::test_releases::mb_medium(vec![
            bae_catalogs::test_releases::mb_track(1, "Track One"),
            bae_catalogs::test_releases::mb_track(2, "Track Two"),
        ])],
        ..bae_catalogs::test_releases::mb_release("release-1", "group-1", "Album Title")
    };
    host.route("ws/2/release-group/group-1", 200, r#"{"id":"group-1"}"#);
    host.route(RELEASE, 200, serde_json::to_vec(&release).unwrap());
    host.reroute_with_headers(RELEASE, 503, "x-ratelimit-zone: global\r\nretry-after: 1\r\n");
    host.hold(RELEASE);
    let providers = FakeCatalogs::over(http.clone()).providers();
    let StoredCandidate { handle, key, tmp: _tmp, .. } =
        picked_stored_candidate_with(providers, http).await;
    let (tell, mut told) = tokio::sync::mpsc::unbounded_channel();
    let steps = CatalogApplySteps::recorded(move |step| {
        tell.send(step).expect("the test reads each step");
    });

    let picking = handle.clone();
    let pick = bae_util::test_spawn::task(async move {
        picking
            .select_candidate_release(
                key,
                bae_identify::PressingLink {
                    record: bae_catalogs::records::LookupRef::new(
                        LookupCatalog::MusicBrainz,
                        "release-1".to_string(),
                    ),
                    partners: vec![],
                },
                steps,
            )
            .await
    });
    let mut next = async || {
        tokio::time::timeout(HANG_GUARD, told.recv())
            .await
            .expect("the pick tells the step")
            .expect("the pick still runs")
    };
    let reading = CatalogApplyStep::ReadingRelease(Catalog::MusicBrainz);
    assert_eq!(next().await, Some(reading));

    // The first refusal begins the row, and the second goes on with it.
    host.wait_for_request(RELEASE, 1).await;
    host.let_one_through();
    host.wait_for_request(RELEASE, 2).await;
    assert_eq!(next().await, Some(CatalogApplyStep::MusicBrainzBusy));

    host.reroute(RELEASE, 200, serde_json::to_vec(&release).unwrap());
    host.let_one_through();
    host.wait_for_request(RELEASE, 3).await;
    host.release();

    assert_eq!(next().await, Some(reading), "the row is said once, and the read follows it");
    assert_eq!(next().await, None);
    tokio::time::timeout(HANG_GUARD, pick)
        .await
        .expect("the pick ends")
        .expect("the pick does not panic")
        .expect("the pick reads the release");
    shut_down(handle).await;
}
