//! Linking a folder to the album its lookup's pressings share, when the
//! person cannot tell which of them the folder is.

use super::*;
use crate::handle::tests::*;
use crate::identification::tests::live_until;
use crate::{PendingStanding, ReleaseLink};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::payloads::ReleasePayloads;
use bae_catalogs::records::{LookupRef, PayloadSource};
use bae_catalogs::source_release::{SourceRelease, UnfetchedDocument, UnfetchedReason};
use bae_catalogs::test_releases::mb_release_json_with_catalog;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_host::FakeHost;
use std::sync::Arc;

async fn link(handle: &ImportServiceHandle, hash: &str) -> Option<ReleaseLink> {
    let tables = handle.services.tables.clone();
    tables
        .load_import_candidate_state(hash)
        .await
        .unwrap()
        .expect("the candidate is stored")
        .release_link
}

/// The pane offers the album only while the rows are several pressings of
/// it; linking it identifies the folder as the album, takes what the
/// pressings share into the draft, and keeps the draft's own value where they
/// differ.
#[tokio::test(flavor = "multi_thread")]
async fn linking_the_album_takes_what_its_pressings_share() {
    let fakes = FakeCatalogs::offline();
    let (handle, _tmp, key, hash) =
        pane_fixture_with(fakes.providers(), bae_util::http::Http::for_test()).await;
    store_two_pressings(&handle, &fakes, &hash).await;
    let before = pane(&handle, &key).await;
    assert_eq!(before.draft().unwrap().release_link, None);
    let bae_identify::IdentifyStateView::Found { offers_shared_album, .. } =
        before.resumed_identify_state.clone()
    else {
        panic!("the stored verdict reads back as found");
    };
    assert!(offers_shared_album, "two pressings of one album are offered");
    let own_numbers: Vec<String> = before
        .draft()
        .unwrap()
        .metadata_draft
        .pressing
        .labels
        .iter()
        .map(|label| label.catalog_number.clone())
        .collect();

    handle.link_candidate_shared_album(key.clone()).await.unwrap();

    let after = pane(&handle, &key).await;
    assert_eq!(after.draft().unwrap().release_link, Some(ReleaseLink::Album(album())));
    assert_eq!(standing(&handle, &key).await, PendingStanding::Identified);
    assert_eq!(after.draft().unwrap().metadata_draft.album_title, "Album Title");
    assert_eq!(after.draft().unwrap().metadata_draft.pressing.year, "1996");
    let label = after
        .draft()
        .unwrap()
        .metadata_draft
        .pressing
        .labels
        .first()
        .expect("the pressings share their label");
    assert_eq!(label.name, "Label Name");
    assert_eq!(
        label.catalog_number,
        own_numbers.first().cloned().unwrap_or_default(),
        "the pressings' numbers differ, so the draft's own stands"
    );
    assert_eq!(
        after.draft().unwrap().metadata_provenance,
        before.draft().unwrap().metadata_provenance,
        "the fields they differ on are still read from where they were"
    );
    assert_eq!(after.placement, crate::CandidatePanePlacement::Pending { folder_check: None });
    assert_eq!(after.draft().unwrap().records, Some(album().records()));
    shut_down(handle).await;
}

/// The pressing `release_id` as an identify run stores one that a Disc ID
/// lookup returned: read from the lookup's answer, short of its own page. It
/// came out in 2004, and nothing says when its album first did.
fn read_to_identify(release_id: &str, catalog_number: &str) -> SourceRelease {
    let json = mb_release_json_with_catalog(release_id, ALBUM, &[1_000, 1_000], catalog_number);
    let mut json: serde_json::Value = serde_json::from_str(&json).unwrap();
    json["date"] = "2004".into();
    let release = LookupRef::new(LookupCatalog::MusicBrainz, release_id);
    let mut stored =
        ReleasePayloads::for_test(release, json.to_string(), Vec::new()).extract().unwrap();
    stored.unfetched.push(UnfetchedDocument {
        document: PayloadSource::MusicBrainz,
        key: release_id.to_string(),
        reason: UnfetchedReason::StoppedShort,
    });
    stored
}

/// The pressings are linked from what identification stored of them, with no
/// catalog to answer. The year they share is the pressing's, and the draft
/// keeps its own album year.
#[tokio::test(flavor = "multi_thread")]
async fn stored_pressings_link_the_album_with_no_catalog_asked() {
    let fakes = FakeCatalogs::offline();
    let (handle, _tmp, key, hash) =
        pane_fixture_with(fakes.providers(), bae_util::http::Http::for_test()).await;
    let read = vec![
        read_to_identify("mb-pressing-1", "CAT-100"),
        read_to_identify("mb-pressing-2", "CAT-200"),
    ];
    store_two_pressings_read_as(&handle, &hash, read).await;
    let before = pane(&handle, &key).await.draft().unwrap().metadata_draft.clone();

    handle.link_candidate_shared_album(key.clone()).await.unwrap();

    assert_eq!(link(&handle, &hash).await, Some(ReleaseLink::Album(album())));
    let after = pane(&handle, &key).await.draft().unwrap().metadata_draft.clone();
    assert_eq!(after.pressing.year, "2004");
    assert_ne!(after.album_year, "2004");
    assert_eq!(after.album_year, before.album_year);
    shut_down(handle).await;
}

/// Importing a folder linked to an album stores the album's record in each
/// catalog, and no pressing's.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_linked_to_an_album_stores_the_album() {
    let fakes = FakeCatalogs::offline();
    let (handle, _tmp, key, hash) =
        pane_fixture_with(fakes.providers(), bae_util::http::Http::for_test()).await;
    store_two_pressings(&handle, &fakes, &hash).await;
    handle.link_candidate_shared_album(key.clone()).await.unwrap();

    let mut events = handle.every_event();
    let import_id = handle.start_import(&key).await.unwrap().expect_queued();
    let (release_id, _) = await_import_outcome(&mut events, &import_id).await.unwrap();
    let records = handle.services.records.get_release_records(&release_id).await.unwrap();
    shut_down(handle).await;
    assert_eq!(records, album().records());
    assert_eq!(
        records[0].page().as_str(),
        format!("https://musicbrainz.org/release-group/{ALBUM}")
    );
}

/// Picking a pressing after all replaces the album link with the pressing.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_replaces_the_album_link() {
    let fakes = FakeCatalogs::offline();
    let (handle, _tmp, key, hash) =
        pane_fixture_with(fakes.providers(), bae_util::http::Http::for_test()).await;
    store_two_pressings(&handle, &fakes, &hash).await;
    handle.link_candidate_shared_album(key.clone()).await.unwrap();
    let mut summaries = handle.follow_candidate_summary_for_test(Some(key.clone()));
    let linked = summaries.next_inline().await.unwrap().result.unwrap().unwrap();
    assert_eq!(linked.release_link, Some(ReleaseLink::Album(album())));

    pick(&handle, &key, "mb-pressing-2").await;

    let picked = tokio::time::timeout(HANG_GUARD, summaries.next_inline())
        .await
        .expect("the summary reads the picked pressing")
        .unwrap()
        .result
        .unwrap()
        .unwrap();
    assert_eq!(
        picked.release_link,
        Some(ReleaseLink::Pressing(bae_identify::PressingLink {
            record: LookupRef::new(LookupCatalog::MusicBrainz, "mb-pressing-2"),
            partners: Vec::new(),
        }))
    );
    drop(summaries);
    shut_down(handle).await;
}

/// With one pressing offered there is no album to be unsure about, and the
/// command is refused with nothing written.
#[tokio::test(flavor = "multi_thread")]
async fn linking_the_album_without_several_pressings_is_refused() {
    let (handle, _tmp, key, hash) = pane_fixture().await;
    assert!(handle.link_candidate_shared_album(key.clone()).await.is_err());
    assert_eq!(link(&handle, &hash).await, None);
    shut_down(handle).await;
}

/// While the servers turn everyone away, the candidate's pane says MusicBrainz
/// is busy as *Not sure* reads the pressings' releases, and stops saying it
/// once MusicBrainz answers.
#[tokio::test(flavor = "multi_thread")]
async fn linking_the_album_says_musicbrainz_is_busy_until_it_answers() {
    /// The request for the first pressing's own document.
    const FIRST: &str = "release/mb-pressing-1";
    let host = FakeHost::start().await;
    // Each wait between requests passes as it is armed.
    let waits =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let http = bae_util::http::Http::for_test()
        .serve("musicbrainz.org", host.base_url())
        .serve("coverartarchive.org", host.base_url())
        .on_clock(waits);
    for (release_id, number) in [("mb-pressing-1", "CAT-100"), ("mb-pressing-2", "CAT-200")] {
        let release = mb_release_json_with_catalog(release_id, ALBUM, &[1000, 2000], number);
        host.route(&format!("release/{release_id}"), 200, release);
    }
    host.route(&format!("ws/2/release-group/{ALBUM}"), 200, format!(r#"{{"id":"{ALBUM}"}}"#));
    let answer = mb_release_json_with_catalog("mb-pressing-1", ALBUM, &[1000, 2000], "CAT-100");
    host.reroute_with_headers(FIRST, 503, "x-ratelimit-zone: global\r\nretry-after: 1\r\n");
    host.hold(FIRST);
    let providers = FakeCatalogs::over(http.clone()).providers();
    let (handle, _tmp, key, hash) = pane_fixture_with(providers, http).await;
    store_two_pressings_read_as(&handle, &hash, Vec::new()).await;
    let mut shown = handle.services.tables.subscribe_candidate_runtime(&key);

    let (linking, linked) = (handle.clone(), key.clone());
    let linking =
        bae_util::test_spawn::task(
            async move { linking.link_candidate_shared_album(linked).await },
        );
    // The first refusal begins the row, and the second goes on with it.
    host.wait_for_request(FIRST, 1).await;
    host.let_one_through();
    host.wait_for_request(FIRST, 2).await;
    live_until(&mut shown, |view| view.musicbrainz_busy).await;

    host.reroute(FIRST, 200, answer);
    host.let_one_through();
    host.wait_for_request(FIRST, 3).await;
    host.release();
    live_until(&mut shown, |view| !view.musicbrainz_busy).await;

    tokio::time::timeout(HANG_GUARD, linking)
        .await
        .expect("the link ends")
        .expect("the link does not panic")
        .expect("the link reads the releases");
    shut_down(handle).await;
}
