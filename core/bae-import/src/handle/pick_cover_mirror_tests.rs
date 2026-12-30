//! The covers of a pick read from a mirror: the archive's and discogs.com's
//! in turn, fetched for the pick and offered in the picker.

use super::*;

/// Neither a run's reads nor its pick ask discogs.com for a picture while a
/// cover before the Discogs release's gives one.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_whose_own_cover_is_there_asks_discogs_com_for_no_picture() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 200).await;

    identify_and_pick_discogs_com(&fixture, &dir).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, OWN_FRONT));
    assert_eq!(mirror.count_containing(DISCOGS_RELEASE), 1);
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 0);
}

/// Where the release's own cover is not there, the pick asks discogs.com what
/// the Discogs release read from the mirror lists, and takes that picture.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_asks_discogs_com_when_its_covers_come_to_a_discogs_release() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;

    identify_and_pick_discogs_com(&fixture, &dir).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
    assert_eq!(fixture.provider.count_containing("/release-group/rg-mirrored/front"), 0);
}

/// A release the mirror answers for says nothing of its own cover: the pick
/// asks the archive for it, and takes the release group's where it has none.
#[tokio::test(flavor = "multi_thread")]
async fn a_mirrored_release_with_no_front_of_its_own_takes_the_albums() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable_linking(&mirror, 404, serde_json::json!([])).await;
    let album = "/release-group/rg-mirrored/front";
    fixture.provider.route(album, 200, cover_png());

    identify(&fixture, &dir).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, album));
    assert_eq!(fixture.provider.count_containing(OWN_FRONT), 1);
    assert_eq!(cover_failure(&fixture, &dir).await, None);
}

/// discogs.com can have deleted a page that the mirror still has: its 404 says
/// it lists no picture, which is no failure to retry.
#[tokio::test(flavor = "multi_thread")]
async fn a_page_discogs_com_no_longer_has_fails_no_fetch() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;
    fixture.provider.reroute(DISCOGS_RELEASE, 404, "not found");

    identify_and_pick_discogs_com(&fixture, &dir).await;

    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
    assert_eq!(cover_failure(&fixture, &dir).await, None);
    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await));
}

/// A release discogs.com no longer has lists no picture, so a pick goes on to
/// its master's.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_of_a_release_discogs_com_no_longer_has_takes_the_masters_picture() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let fixture = Fixture::mirrored(&mirror).await;
    fixture.use_discogs().await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let track = |position: &str| {
        serde_json::json!({ "position": position, "title": "Track Title", "duration": "0:01",
            "type_": "track" })
    };
    let release = serde_json::json!({ "id": 5550001, "title": "Album", "master_id": 777,
        "artists": [{ "id": 1, "name": "Artist Name" }],
        "tracklist": [track("1"), track("2")] });
    mirror.route(DISCOGS_RELEASE, 200, release.to_string());
    mirror.route("/masters/777", 200, r#"{"id":777,"title":"Album"}"#);
    fixture.provider.route(DISCOGS_RELEASE, 404, "not found");
    let front = format!("https://images.example{DISCOGS_FRONT}");
    let master = serde_json::json!({ "id": 777, "title": "Album",
        "images": [{ "type": "primary", "uri": front }] });
    fixture.provider.route("/masters/777", 200, master.to_string());
    fixture.provider.route(DISCOGS_FRONT, 200, cover_png());
    fixture.scan(1).await;

    let pressing = bae_identify::PressingLink {
        record: bae_catalogs::records::LookupRef::new(
            bae_catalogs::catalog::LookupCatalog::Discogs,
            "5550001".to_string(),
        ),
        partners: vec![],
    };
    // The release is read from the mirror, and discogs.com is picked before
    // its pictures are asked for.
    mirror.hold("/masters/777");
    let picking = fixture.import.select_candidate_release(
        crate::CandidateKey::folder(&dir),
        pressing,
        crate::CatalogApplySteps::unread(),
    );
    let (picked, ()) = tokio::join!(picking, async {
        mirror.wait_for_request("/masters/777", 1).await;
        pick_discogs_server(&fixture, bae_catalogs::servers::CatalogServer::Official).await;
        mirror.release();
    });
    picked.unwrap();

    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
}

/// A failed request for a list of pictures, where no later cover gives one,
/// fails the fetch and names Discogs; Retry goes through the covers again and
/// asks for the list once more.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_list_of_pictures_names_discogs_and_retry_asks_for_it_again() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;
    fixture.provider.reroute(DISCOGS_RELEASE, 500, "server error");

    identify_and_pick_discogs_com(&fixture, &dir).await;

    let failure = cover_failure(&fixture, &dir).await.expect("the pane states the failure");
    assert!(
        matches!(
            failure,
            CoverFailure::Lookup(bae_catalogs::search::SourceFailure {
                source: bae_catalogs::catalog::Catalog::Discogs,
                ..
            })
        ),
        "{failure:?}"
    );

    let front = format!("https://images.example{DISCOGS_FRONT}");
    fixture.provider.reroute(
        DISCOGS_RELEASE,
        200,
        serde_json::json!({ "id": 5550001, "images": [{ "type": "primary", "uri": front }],
            "title": "Album" })
        .to_string(),
    );
    fixture.identification().pane_retry_cover(crate::CandidateKey::folder(&dir)).await.unwrap();
    drained(&fixture).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
    assert_eq!(cover_failure(&fixture, &dir).await, None);
}

/// A fetch that resumes when the library opens goes through the stored covers
/// too.
#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_resumed_on_opening_goes_on_to_the_next_cover() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;
    fixture.provider.hold(OWN_FRONT);
    fixture.start_explicit_lookup(&dir);
    fixture.provider.wait_for_request(OWN_FRONT, 1).await;
    pick_discogs_server(&fixture, bae_catalogs::servers::CatalogServer::Official).await;
    close_library(&fixture).await;
    fixture.provider.release();

    let reopened = fixture.parts.start().await.unwrap();
    let identification = reopened.start_identification_queue();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the queue has nothing left to do");

    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
    bae_util::test_spawn::on_blocking_pool(move || {
        identification.stop();
        reopened.stop_and_join();
    })
    .await;
}

/// The picker of a candidate linked to a pressing read from the mirror asks
/// discogs.com for the pictures of its Discogs release while discogs.com is
/// picked; with the mirror picked it offers the other pictures, and no error.
#[tokio::test(flavor = "multi_thread")]
async fn a_picker_asks_discogs_com_for_a_mirrored_releases_pictures_while_it_is_picked() {
    use bae_catalogs::servers::CatalogServer;
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 200).await;
    identify(&fixture, &dir).await;
    let key = crate::CandidateKey::folder(&dir);
    // The archive lists no index of the release's or the group's pictures.
    fixture.provider.route("/release/mb-mirrored", 404, "");
    fixture.provider.route("/release-group/rg-mirrored", 404, "");
    let offered = || async {
        let covers = fixture.tables().catalog_covers_of(&key).await.unwrap();
        covers.iter().filter(|cover| cover.image.url.ends_with(DISCOGS_FRONT)).count()
    };

    fixture.import.refresh_candidate_covers(&key).await.unwrap();
    assert_eq!(offered().await, 0);
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 0);

    pick_discogs_server(&fixture, CatalogServer::Official).await;
    fixture.import.refresh_candidate_covers(&key).await.unwrap();
    assert_eq!(offered().await, 1);
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
}

/// A candidate linked to a pressing read from the mirror, whose own front is
/// there and whose release the archive lists one picture for, at
/// [`ARCHIVE_PICTURE`]; discogs.com answers for its Discogs release with
/// `status`.
async fn mirrored_picker(
    mirror: &bae_util::test_host::FakeHost,
    status: u16,
) -> (Fixture, crate::CandidateKey) {
    let (fixture, dir) = mirrored_matchable(mirror, 200).await;
    identify(&fixture, &dir).await;
    pick_discogs_server(&fixture, bae_catalogs::servers::CatalogServer::Official).await;
    let index = serde_json::json!({ "images": [{ "image": ARCHIVE_PICTURE, "thumbnails": {},
        "types": ["Back"], "comment": "", "front": false }] });
    fixture.provider.route("/release/mb-mirrored", 200, index.to_string());
    fixture.provider.route("/release-group/rg-mirrored", 404, "");
    fixture.provider.reroute(DISCOGS_RELEASE, status, "");
    (fixture, crate::CandidateKey::folder(&dir))
}

/// The picture the archive lists for the release of [`mirrored_picker`].
const ARCHIVE_PICTURE: &str = "https://images.example/back.png";

/// The picker of a pressing whose Discogs release discogs.com no longer has
/// offers the other pictures, and no error.
#[tokio::test(flavor = "multi_thread")]
async fn a_picker_of_a_release_discogs_com_no_longer_has_offers_the_other_pictures() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, key) = mirrored_picker(&mirror, 404).await;

    fixture.import.refresh_candidate_covers(&key).await.unwrap();

    let covers = fixture.tables().catalog_covers_of(&key).await.unwrap();
    let offered: Vec<_> = covers.iter().map(|cover| cover.image.url.as_str()).collect();
    assert_eq!(offered, [ARCHIVE_PICTURE]);
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_picker_whose_request_for_discogs_pictures_fails_fails() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, key) = mirrored_picker(&mirror, 500).await;

    let refreshed = fixture.import.refresh_candidate_covers(&key).await;

    assert!(
        matches!(
            refreshed,
            Err(crate::ImportError::Catalog(bae_catalogs::CatalogError::Discogs(
                bae_catalogs::discogs::client::DiscogsError::Provider { .. }
            )))
        ),
        "{refreshed:?}"
    );
}
