//! The covers of a pick read from a mirror: a pick downloads the Cover Art
//! Archive's alone, and the picker offers discogs.com's too.

use super::*;

/// The front of the matched release's group.
const GROUP_FRONT: &str = "/release-group/rg-mirrored/front";

/// [`mirrored_matchable`] whose release has no front of its own and whose
/// group has one, with discogs.com picked before anything is read, so the
/// Discogs release's answer lists its picture.
async fn matchable_on_discogs_com(mirror: &bae_util::test_host::FakeHost) -> (Fixture, PathBuf) {
    let (fixture, dir) = mirrored_matchable(mirror, 404).await;
    fixture.provider.route(GROUP_FRONT, 200, cover_png());
    pick_discogs_server(&fixture, bae_catalogs::servers::CatalogServer::Official).await;
    (fixture, dir)
}

/// The person's pick of the release `key` of `catalog` for the candidate `dir`.
async fn pick_release(
    fixture: &Fixture,
    dir: &Path,
    catalog: bae_catalogs::catalog::LookupCatalog,
    key: &str,
) {
    let pressing = bae_identify::PressingLink {
        record: bae_catalogs::records::LookupRef::new(catalog, key.to_string()),
        partners: vec![],
    };
    fixture
        .import
        .select_candidate_release(
            crate::CandidateKey::folder(dir),
            pressing,
            crate::CatalogApplySteps::unread(),
        )
        .await
        .unwrap();
}

/// A run's match takes the archive's cover, though discogs.com's answer for its
/// Discogs release lists a picture, which does not hold back the group's front.
#[tokio::test(flavor = "multi_thread")]
async fn a_runs_match_downloads_no_discogs_picture() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = matchable_on_discogs_com(&mirror).await;

    identify(&fixture, &dir).await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, GROUP_FRONT));
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
    assert_eq!(fixture.provider.count_containing(DISCOGS_FRONT), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_persons_pick_downloads_no_discogs_picture() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = matchable_on_discogs_com(&mirror).await;

    pick_release(&fixture, &dir, bae_catalogs::catalog::LookupCatalog::MusicBrainz, "mb-mirrored")
        .await;

    assert!(is_at(&draft_cover(&fixture, &dir).await, GROUP_FRONT));
    assert_eq!(fixture.provider.count_containing(DISCOGS_FRONT), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_match_with_a_discogs_record_alone_keeps_the_folders_own_cover() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = matchable_on_discogs_com(&mirror).await;

    pick_release(&fixture, &dir, bae_catalogs::catalog::LookupCatalog::Discogs, "5550001").await;

    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await));
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 1);
    assert_eq!(fixture.provider.count_containing(DISCOGS_FRONT), 0);
}

/// A release read from a mirror lists no picture of its Discogs release, and a
/// pick asks discogs.com for none, also with discogs.com picked by then.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_asks_discogs_com_for_no_picture_a_mirror_did_not_list() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;

    identify_and_pick_discogs_com(&fixture, &dir).await;

    assert!(is_the_folders_own(&draft_cover(&fixture, &dir).await));
    assert_eq!(fixture.provider.count_containing(DISCOGS_RELEASE), 0);
    assert_eq!(cover_failure(&fixture, &dir).await, None);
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

/// A fetch that resumes when the library opens goes through the stored covers
/// too.
#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_resumed_on_opening_goes_on_to_the_next_cover() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let (fixture, dir) = mirrored_matchable(&mirror, 404).await;
    fixture.provider.route(GROUP_FRONT, 200, cover_png());
    fixture.provider.hold(OWN_FRONT);
    fixture.start_explicit_lookup(&dir).await;
    fixture.provider.wait_for_request(OWN_FRONT, 1).await;
    close_library(&fixture).await;
    fixture.provider.release();

    let reopened = fixture.parts.start().await.unwrap();
    let identification = reopened.start_identification_queue();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the queue has nothing left to do");

    assert!(is_at(&draft_cover(&fixture, &dir).await, GROUP_FRONT));
    bae_util::test_spawn::on_blocking_pool(move || {
        identification.stop();
        reopened.stop_and_join();
    })
    .await;
}

/// The picker of a candidate linked to a pressing read from the mirror asks
/// discogs.com for the pictures of its Discogs release while discogs.com is
/// picked, and a chosen one is saved; with the mirror picked it offers the
/// other pictures, and no error.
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

    let covers = fixture.tables().catalog_covers_of(&key).await.unwrap();
    let listed = covers
        .into_iter()
        .find(|cover| cover.image.url.ends_with(DISCOGS_FRONT))
        .expect("the picker offers discogs.com's picture");
    let chosen =
        crate::CoverSelection::Remote(listed.image, bae_catalogs::catalog::Catalog::Discogs);
    fixture.import.set_candidate_cover(&key, chosen).await.unwrap();

    assert!(is_at(&draft_cover(&fixture, &dir).await, DISCOGS_FRONT));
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
