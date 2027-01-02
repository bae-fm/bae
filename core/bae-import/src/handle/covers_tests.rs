//! The catalog covers a candidate offers: those the catalogs show for its
//! picked releases or album as stored, none for a draft read from the tags or
//! an unlinked candidate, and what a fetch stored for its link; and the lists a
//! library release's gallery follows, from its records.

use super::*;
use crate::handle::tests::*;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::remote_image::{DownscaledCopy, RemoteImageSet};
use bae_catalogs::test_image_host::{RemoteImageHost, TEST_IMAGE_HOST};
use bae_catalogs::test_releases::seed_mb_release_with_front;
use bae_catalogs::test_releases::seed_two_track_discogs_release;
use bae_types::picture_slot::{PictureFit, PictureSlot};
use bae_util::test_files::TestFolder;
use bae_util::test_host::FakeHost;

/// The fixture candidate, picked as `release_id`, whose release the Cover
/// Art Archive states a front image for. The archive holds no image there,
/// so the pick fetches none and the folder's own cover stands.
async fn picked_with_front(
    release_id: &str,
) -> (ImportServiceHandle, TestFolder, crate::CandidateKey, String) {
    let archive = bae_util::http::serve_not_found().await;
    let http = bae_util::http::Http::for_test().serve("coverartarchive.org", &archive);
    let fakes = FakeCatalogs::over(http.clone());
    let (handle, tmp, key, hash) = pane_fixture_with(fakes.providers(), http).await;
    seed_mb_release_with_front(&fakes, release_id, "CAT-1");
    pick(&handle, &key, release_id).await;
    (handle, tmp, key, hash)
}

/// The addresses of the catalog covers the candidate at `key` offers, in
/// order.
async fn offered(handle: &ImportServiceHandle, key: &crate::CandidateKey) -> Vec<String> {
    let covers = handle.services.tables.catalog_covers_of(key).await.unwrap();
    covers.into_iter().map(|cover| cover.image.url).collect()
}

/// Whether the last cover fetch of the candidate at `key` found it linked.
async fn fetch_linked(handle: &ImportServiceHandle, key: &crate::CandidateKey) -> Option<bool> {
    handle.services.tables.cover_fetch_linked(key).await.unwrap()
}

fn front_of(release_id: &str) -> String {
    format!("{}/release/{release_id}/front", bae_catalogs::remote_image::ARCHIVE)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pick_offers_its_releases_covers() {
    let (handle, _tmp, key, _hash) = picked_with_front("offering-release").await;
    assert_eq!(offered(&handle, &key).await, [front_of("offering-release")]);
    shut_down(handle).await;
}

/// Reading the draft from the files' tags keeps the link, and the draft is no
/// longer the pressing's, so it is offered none of its covers.
#[tokio::test(flavor = "multi_thread")]
async fn a_draft_read_from_the_tags_offers_no_catalog_cover() {
    let (handle, _tmp, key, _hash) = picked_with_front("tags-release").await;
    handle.select_candidate_file_tags(key.clone()).await.unwrap();
    assert!(pane(&handle, &key).await.draft().unwrap().release_link.is_some());
    assert_eq!(offered(&handle, &key).await, Vec::<String>::new());
    shut_down(handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn unlinking_offers_no_catalog_cover() {
    let (handle, _tmp, key, _hash) = picked_with_front("unlinked-release").await;
    handle.unlink_candidate_release(key.clone()).await.unwrap();
    assert_eq!(offered(&handle, &key).await, Vec::<String>::new());
    shut_down(handle).await;
}

/// Linking the album its pressings are of keeps the draft read from the
/// pressing picked before, and an album offers no pressing's covers.
#[tokio::test(flavor = "multi_thread")]
async fn linking_the_album_offers_no_catalog_cover() {
    let archive = bae_util::http::serve_not_found().await;
    let http = bae_util::http::Http::for_test().serve("coverartarchive.org", &archive);
    let fakes = FakeCatalogs::over(http.clone());
    let (handle, _tmp, key, hash) = pane_fixture_with(fakes.providers(), http).await;
    store_two_pressings(&handle, &fakes, &hash).await;
    seed_mb_release_with_front(&fakes, "mb-pressing-1", "CAT-100");
    pick(&handle, &key, "mb-pressing-1").await;
    assert_eq!(offered(&handle, &key).await, [front_of("mb-pressing-1")]);

    handle.link_candidate_shared_album(key.clone()).await.unwrap();

    assert_eq!(offered(&handle, &key).await, Vec::<String>::new());
    shut_down(handle).await;
}

/// The offer is stored with the link from its releases as stored, so a pick
/// that stores the release again from a fuller read offers what it holds now.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_stored_again_offers_what_it_holds_now() {
    let archive = bae_util::http::serve_not_found().await;
    // The archive has no picture to give, so a pick's fetch goes through its
    // covers and finds none.
    let http = bae_util::http::Http::for_test().serve("coverartarchive.org", &archive);
    let fakes = FakeCatalogs::over(http.clone());
    let (handle, _tmp, key, _hash) = pane_fixture_with(fakes.providers(), http).await;
    handle
        .services
        .catalogs
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    // The release links a Discogs release that Discogs does not answer yet,
    // so the pick's read of it fails.
    let release_id = "refetched-release";
    let mut release: serde_json::Value = serde_json::from_str(
        &bae_catalogs::test_releases::two_track_mb_release_json(release_id, ""),
    )
    .unwrap();
    release["release-group"] = serde_json::Value::Null;
    release["cover-art-archive"]["front"] = true.into();
    release["relations"] =
        serde_json::json!([{ "url": { "resource": "https://www.discogs.com/release/5555" } }]);
    fakes.seed_musicbrainz_release(release_id, release.to_string());
    pick(&handle, &key, release_id).await;
    assert_eq!(offered(&handle, &key).await, [front_of(release_id)]);

    // Discogs now answers with the linked release's image, and the person
    // picks the release again, which reads it again.
    fakes.seed_discogs_release(
        "5555",
        serde_json::json!({
            "id": 5555,
            "title": "Album Title",
            "images": [{ "type": "primary", "uri": "https://images.example/back.jpg" }],
        })
        .to_string(),
    );
    pick(&handle, &key, release_id).await;

    assert_eq!(
        offered(&handle, &key).await,
        [front_of(release_id), "https://images.example/back.jpg".to_string()]
    );
    shut_down(handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_for_a_candidate_without_metadata_stores_it_unlinked() {
    let StoredCandidate { handle, key, tmp: _tmp, .. } = stored_candidate().await;
    handle.refresh_candidate_covers(&key).await.unwrap();
    let linked = fetch_linked(&handle, &key).await;
    shut_down(handle).await;
    assert_eq!(linked, Some(false));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_for_a_draft_read_from_file_tags_stores_it_unlinked() {
    let (handle, _tmp, key, _) = pane_fixture().await;
    handle.refresh_candidate_covers(&key).await.unwrap();
    let linked = fetch_linked(&handle, &key).await;
    shut_down(handle).await;
    assert_eq!(linked, Some(false));
}

/// While the candidate keeps the link bae fetched the covers for, it offers
/// those covers in place of the pressing's own; once the link changes, it has
/// no fetch until the next one.
#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_shows_while_the_link_it_was_fetched_for_stands() {
    let (handle, _tmp, key, hash) = picked_with_front("fetched-release").await;
    let tables = handle.services.tables.clone();
    let link =
        tables.candidate_cover_link(&hash).await.unwrap().expect("the pick linked the candidate");
    let fetched = bae_catalogs::remote_image::RemoteCover {
        image: bae_catalogs::remote_image::RemoteImageSet::original(
            "https://images.example/fetched.jpg".to_string(),
        ),
        label: bae_catalogs::remote_image::CoverLabel::Lead { release_group: false },
        source: bae_catalogs::remote_image::CoverService::MusicBrainz,
        standing: bae_catalogs::remote_image::CoverStanding::Stated,
    };
    tables.replace_candidate_covers(&hash, Some((link, vec![fetched]))).await.unwrap();
    assert_eq!(offered(&handle, &key).await, ["https://images.example/fetched.jpg".to_string()]);
    assert_eq!(fetch_linked(&handle, &key).await, Some(true));

    handle.unlink_candidate_release(key.clone()).await.unwrap();

    let (linked, covers) = (fetch_linked(&handle, &key).await, offered(&handle, &key).await);
    shut_down(handle).await;
    assert_eq!(linked, None);
    assert_eq!(covers, Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn unlinked_cover_gallery_for_library_release() {
    let (parts, records, _tmp) = setup_test_import().await;
    let artist = make_person("Artist Name", None, None);
    bae_records::test_fixtures::test_records(&records).insert_person(&artist).await.unwrap();
    let (_album, release) = insert_library_release(&records, &artist.id, "Album Title").await;
    let handle = parts.start().await.unwrap();
    handle.refresh_release_covers(&release.id).await.unwrap();
    let fetched =
        bae_records::test_fixtures::test_cover_lists(&records).fetched(&release.id).await.unwrap();
    shut_down(handle).await;
    assert_eq!(fetched, Some(false), "the fetch stored that no catalog links the release");
}

#[tokio::test(flavor = "multi_thread")]
async fn cover_gallery_reports_unconfigured_discogs_as_failure() {
    let (parts, records, _tmp) = setup_test_import().await;
    let artist = make_person("Artist Name", None, None);
    bae_records::test_fixtures::test_records(&records).insert_person(&artist).await.unwrap();
    let (_album, release) = insert_library_release(&records, &artist.id, "Album Title").await;
    bae_records::test_fixtures::test_records(&records)
        .insert_release_records(
            &release.id,
            &[bae_catalogs::records::ReleaseRecord::stored(
                &bae_catalogs::records::MetadataRef::new(
                    bae_catalogs::catalog::Catalog::Discogs,
                    "22",
                )
                .unwrap(),
                Some("11".to_string()),
            )],
        )
        .await
        .unwrap();
    let handle = parts.start().await.unwrap();
    let result = handle.refresh_release_covers(&release.id).await;
    let fetched =
        bae_records::test_fixtures::test_cover_lists(&records).fetched(&release.id).await.unwrap();
    shut_down(handle).await;
    let error = result.unwrap_err();
    assert!(matches!(
        error,
        crate::ImportError::Catalog(bae_catalogs::CatalogError::DiscogsNotConfigured)
    ));
    assert_eq!(error.category(), bae_diagnostics::UiErrorCategory::DiscogsKeyMissing);
    // The failed fetch stored no answer.
    assert_eq!(fetched, None);
}

/// With Discogs switched off, a release whose only record is on Discogs
/// has no picture to offer, and nothing is missing.
#[tokio::test(flavor = "multi_thread")]
async fn cover_gallery_with_discogs_off_offers_nothing_and_no_error() {
    let (parts, records, _tmp) = setup_test_import().await;
    let artist = make_person("Artist Name", None, None);
    bae_records::test_fixtures::test_records(&records).insert_person(&artist).await.unwrap();
    let (_album, release) = insert_library_release(&records, &artist.id, "Album Title").await;
    bae_records::test_fixtures::test_records(&records)
        .insert_release_records(
            &release.id,
            &[bae_catalogs::records::ReleaseRecord::stored(
                &bae_catalogs::records::MetadataRef::new(
                    bae_catalogs::catalog::Catalog::Discogs,
                    "22",
                )
                .unwrap(),
                Some("11".to_string()),
            )],
        )
        .await
        .unwrap();
    bae_preferences::PreferencesRow::new(records.clone())
        .set_catalog_enabled(
            bae_catalogs::servers::BuildServers::Official,
            bae_catalogs::catalog::LookupCatalog::Discogs,
            false,
        )
        .await
        .unwrap();
    let handle = parts.start().await.unwrap();

    handle.refresh_release_covers(&release.id).await.unwrap();

    let fetched =
        bae_records::test_fixtures::test_cover_lists(&records).fetched(&release.id).await.unwrap();
    shut_down(handle).await;
    assert_eq!(fetched, Some(true));
}

/// Without a key Discogs is not asked, and a release that also has a
/// MusicBrainz record offers the Cover Art Archive's pictures.
#[tokio::test(flavor = "multi_thread")]
async fn cover_gallery_without_a_discogs_key_offers_the_other_catalogs_pictures() {
    use bae_catalogs::catalog::Catalog;
    use bae_catalogs::records::{MetadataRef, ReleaseRecord};
    let images = RemoteImageHost::start().await;
    let picture = format!("https://{TEST_IMAGE_HOST}/front.png");
    let gallery = serde_json::json!({"images": [{
        "image": picture, "thumbnails": {}, "types": ["Front"], "comment": "", "front": true
    }]});
    images.serve_image("/release/gallery-release/", serde_json::to_vec(&gallery).unwrap());
    let http = images.route(bae_util::http::Http::for_test());
    let (parts, records, _tmp) =
        setup_test_import_with(FakeCatalogs::over(http.clone()).providers(), http).await;
    let artist = make_person("Artist Name", None, None);
    bae_records::test_fixtures::test_records(&records).insert_person(&artist).await.unwrap();
    let (_album, release) = insert_library_release(&records, &artist.id, "Album Title").await;
    let record =
        |catalog, key| ReleaseRecord::stored(&MetadataRef::new(catalog, key).unwrap(), None);
    bae_records::test_fixtures::test_records(&records)
        .insert_release_records(
            &release.id,
            &[record(Catalog::Discogs, "22"), record(Catalog::MusicBrainz, "gallery-release")],
        )
        .await
        .unwrap();
    let handle = parts.start().await.unwrap();
    let offered = handle.release_covers(&release.id).await;
    shut_down(handle).await;
    let urls: Vec<_> = offered.unwrap().unwrap().into_iter().map(|cover| cover.image.url).collect();
    assert_eq!(urls, [picture]);
}

/// The test transport whose discogs.com and Cover Art Archive are `host`.
fn catalogs_at(host: &FakeHost) -> bae_util::http::Http {
    bae_util::http::Http::for_test()
        .serve("api.discogs.com", host.base_url())
        .serve("coverartarchive.org", host.base_url())
}

/// The picker of a candidate linked to an album whose Discogs master
/// discogs.com no longer has offers the other catalog's pictures, and no
/// error.
#[tokio::test(flavor = "multi_thread")]
async fn a_picker_of_a_master_discogs_com_no_longer_has_offers_the_other_pictures() {
    use bae_catalogs::catalog::Catalog;
    use bae_catalogs::records::MetadataRef;
    let host = FakeHost::start().await;
    let http = catalogs_at(&host);
    let (handle, _tmp, key, hash) =
        pane_fixture_with(FakeCatalogs::over(http.clone()).providers(), http).await;
    handle
        .services
        .catalogs
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    let picture = "https://images.example/front.png";
    let index = serde_json::json!({ "images": [{ "image": picture, "thumbnails": {},
        "types": ["Front"], "comment": "", "front": true }] });
    host.route("/release-group/mb-group", 200, index.to_string());
    host.route("/masters/909", 404, "not found");
    let album = [(Catalog::MusicBrainz, "mb-group"), (Catalog::Discogs, "909")]
        .map(|(catalog, key)| MetadataRef::new(catalog, key).unwrap());
    let link = crate::ReleaseLink::Album(bae_identify::AlbumLink::new(album).expect("one album"));
    handle.services.tables.replace_link(&hash, Some(&link), &[]).await.unwrap();

    handle.refresh_candidate_covers(&key).await.unwrap();

    let offered = offered(&handle, &key).await;
    shut_down(handle).await;
    assert_eq!(offered, [picture]);
    assert_eq!(host.count_containing("/masters/909"), 1);
}

/// The picture of the Discogs release, and that of its master.
const RELEASE_PICTURE: &str = "https://images.example/release.png";
const MASTER_PICTURE: &str = "https://images.example/master.png";

/// A library release whose record names the Discogs release 22 and its master
/// 11, in a library that holds a Discogs key. discogs.com, at `host`, answers
/// for the release with `release` and for the master with `master`, each with
/// its one picture.
async fn discogs_library_release(
    host: &FakeHost,
    release: u16,
    master: u16,
) -> (ImportServiceHandle, TestFolder, bae_store::Store, String) {
    let images = |uri: &str| serde_json::json!([{ "type": "primary", "uri": uri }]);
    let document = serde_json::json!({ "id": 22, "title": "Album Title", "master_id": 11,
        "images": images(RELEASE_PICTURE) });
    host.route("/releases/22", release, document.to_string());
    let document = serde_json::json!({ "id": 11, "title": "Album Title",
        "images": images(MASTER_PICTURE) });
    host.route("/masters/11", master, document.to_string());
    let http = catalogs_at(host);
    let (parts, records, tmp) =
        setup_test_import_with(FakeCatalogs::over(http.clone()).providers(), http).await;
    let artist = make_person("Artist Name", None, None);
    bae_records::test_fixtures::test_records(&records).insert_person(&artist).await.unwrap();
    let (_album, stored) = insert_library_release(&records, &artist.id, "Album Title").await;
    let record =
        bae_catalogs::records::MetadataRef::new(bae_catalogs::catalog::Catalog::Discogs, "22")
            .unwrap();
    bae_records::test_fixtures::test_records(&records)
        .insert_release_records(
            &stored.id,
            &[bae_catalogs::records::ReleaseRecord::stored(&record, Some("11".to_string()))],
        )
        .await
        .unwrap();
    let handle = parts.start().await.unwrap();
    handle
        .services
        .catalogs
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    (handle, tmp, records, stored.id)
}

/// The addresses of the pictures the last fetch stored for the library
/// release, in order.
async fn stored_for_release(records: &bae_store::Store, release_id: &str) -> Vec<String> {
    let lists = bae_records::test_fixtures::test_cover_lists(records);
    let covers = lists.offered(release_id).await.unwrap();
    covers.into_iter().map(|cover| cover.image.url).collect()
}

/// A master discogs.com no longer has leaves the release's own pictures.
#[tokio::test(flavor = "multi_thread")]
async fn a_master_discogs_com_no_longer_has_keeps_the_releases_pictures() {
    let host = FakeHost::start().await;
    let (handle, _tmp, records, release_id) = discogs_library_release(&host, 200, 404).await;

    handle.refresh_release_covers(&release_id).await.unwrap();

    let stored = stored_for_release(&records, &release_id).await;
    shut_down(handle).await;
    assert_eq!(stored, [RELEASE_PICTURE]);
}

/// A release discogs.com no longer has names no master, so the master of the
/// library's record is asked for its pictures.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_discogs_com_no_longer_has_offers_the_recorded_masters_pictures() {
    let host = FakeHost::start().await;
    let (handle, _tmp, records, release_id) = discogs_library_release(&host, 404, 200).await;

    handle.refresh_release_covers(&release_id).await.unwrap();

    let stored = stored_for_release(&records, &release_id).await;
    shut_down(handle).await;
    assert_eq!(stored, [MASTER_PICTURE]);
}

/// Another failure of a page's request is the lookup's, which stores nothing.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_request_for_a_masters_pictures_fails_the_lookup() {
    let host = FakeHost::start().await;
    let (handle, _tmp, records, release_id) = discogs_library_release(&host, 200, 500).await;

    let refreshed = handle.refresh_release_covers(&release_id).await;

    let fetched =
        bae_records::test_fixtures::test_cover_lists(&records).fetched(&release_id).await.unwrap();
    shut_down(handle).await;
    assert!(matches!(refreshed, Err(crate::ImportError::Catalog(_))), "{refreshed:?}");
    assert_eq!(fetched, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn refreshing_a_linked_cover_gallery_reads_the_link_once() {
    let fakes = FakeCatalogs::offline();
    let (handle, _tmp, key, _) =
        pane_fixture_with(fakes.providers(), bae_util::http::Http::for_test()).await;
    handle
        .services
        .catalogs
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    let release_id = "70000003";
    seed_two_track_discogs_release(&fakes, release_id);
    handle
        .select_candidate_release(
            key.clone(),
            bae_identify::PressingLink {
                record: bae_catalogs::records::LookupRef::new(
                    bae_catalogs::catalog::LookupCatalog::Discogs,
                    release_id.to_string(),
                ),
                partners: vec![],
            },
            crate::CatalogApplySteps::unread(),
        )
        .await
        .unwrap();
    // The pick asked Discogs for the release, and a task of its own records
    // what the answer proved about the key, which reads the preferences.
    handle.services.catalogs.wait_for_writes().await;
    let counter = handle.services.store.track_work_for_test().await.unwrap();
    handle.require_release_candidate(&key).await.unwrap();
    let candidate_reads = counter.take().app_read_statements;

    let refreshed = handle.refresh_candidate_covers(&key).await;
    let refresh_reads = counter.take().app_read_statements;
    let (linked, covers) = (fetch_linked(&handle, &key).await, offered(&handle, &key).await);
    shut_down(handle).await;
    refreshed.unwrap();
    // The refresh reads the candidate's link and the releases that link names.
    assert_eq!(refresh_reads, candidate_reads + 2);
    assert_eq!(linked, Some(true));
    assert_eq!(covers, Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cropping_slot_gets_the_catalog_copy_that_covers_it() {
    let images = RemoteImageHost::start().await;
    let http = bae_util::http::Http::for_test().serve(TEST_IMAGE_HOST, images.origin());
    let fixture = stored_candidate_with(FakeCatalogs::offline().providers(), http).await;
    let serve = |path: &str, width: u32, height: u32| {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::RgbImage::new(width, height).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        images.serve_image(path, bytes.into_inner())
    };
    let image = RemoteImageSet::with_copies(
        serve("/front.png", 1000, 500),
        vec![
            DownscaledCopy { url: serve("/front-250.png", 250, 125), max_edge: 250 },
            DownscaledCopy { url: serve("/front-500.png", 500, 250), max_edge: 500 },
        ],
    );
    let fetched = |fit| {
        fixture
            .handle
            .fetch_remote_image_bytes(image.clone(), Some(PictureSlot { pixels: 200, fit }))
    };

    let cropped = fetched(PictureFit::Cover).await.unwrap().unwrap().bytes;
    let whole = fetched(PictureFit::Contain).await.unwrap().unwrap().bytes;
    shut_down(fixture.handle).await;

    assert_eq!(bae_util::stored_image::dimensions(&cropped).unwrap(), (500, 250));
    assert_eq!(bae_util::stored_image::dimensions(&whole).unwrap(), (250, 125));
}
