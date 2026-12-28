//! What an import takes from the candidate's stored link: the records it
//! commits and the library album they choose, with no request to a catalog.

use super::*;
use crate::handle::tests::*;
use crate::identification::tests::*;
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::records::LookupRef;
use bae_catalogs::test_releases::mb_release_with_works;
use bae_catalogs::test_releases::seed_two_track_discogs_release;
use bae_catalogs::test_releases::two_track_mb_release_json;
use bae_util::test_files::TestFolder;
use bae_util::test_host::FakeHost;

/// A candidate picked by hand from a MusicBrainz release crediting one person,
/// whose release group MusicBrainz failed to answer at the pick and answers
/// from then on. The stored release is short of what its catalog now says, so a
/// read of it at import would send a request.
pub(super) struct PickedRelease {
    pub(super) handle: ImportServiceHandle,
    /// The store the handle was started over.
    pub(super) db: bae_store::Store,
    pub(super) key: crate::CandidateKey,
    pub(super) host: FakeHost,
    pub(super) tmp: TestFolder,
}

pub(super) async fn picked_release() -> PickedRelease {
    let host = FakeHost::start().await;
    let waits = std::sync::Arc::new(coven::PollingClock::new(std::sync::Arc::new(
        coven::FixedClock::new(std::time::UNIX_EPOCH),
    )));
    let http = bae_util::http::Http::for_test()
        .serve("musicbrainz.org", host.base_url())
        .serve("coverartarchive.org", host.base_url())
        .serve("api.discogs.com", host.base_url())
        .on_clock(waits);
    let release = bae_catalogs::musicbrainz::MbReleaseResponse {
        media: vec![bae_catalogs::test_releases::mb_medium(vec![
            bae_catalogs::test_releases::mb_track(1, "Track One"),
            bae_catalogs::test_releases::mb_track(2, "Track Two"),
        ])],
        ..bae_catalogs::test_releases::mb_release("release-1", "group-1", "Album Title")
    };
    host.route("ws/2/release-group/group-1", 500, "");
    host.route("ws/2/release/release-1", 200, serde_json::to_vec(&release).unwrap());

    let providers = FakeCatalogs::over(http.clone()).providers();
    let StoredCandidate { handle, db, key, tmp, .. } =
        picked_stored_candidate_with(providers, http).await;
    pick_mb(&handle, &key, "release-1").await;
    host.reroute("ws/2/release-group/group-1", 200, r#"{"id":"group-1"}"#);
    PickedRelease { handle, db, key, host, tmp }
}

/// Import `key` and return the release it wrote.
async fn imported(handle: &ImportServiceHandle, key: &crate::CandidateKey) -> String {
    let mut events = handle.every_event();
    let import_id = handle.start_import(key).await.unwrap().expect_queued();
    let (release_id, _) = await_import_outcome(&mut events, &import_id)
        .await
        .unwrap_or_else(|error| panic!("import failed: {error}"));
    release_id
}

/// The catalog and key of each record the library release `release_id` holds.
async fn records_of(handle: &ImportServiceHandle, release_id: &str) -> Vec<(Catalog, String)> {
    let records = handle.services.records.get_release_records(release_id).await.unwrap();
    records.iter().map(|record| (record.catalog(), record.key().to_string())).collect()
}

/// An import of a pick by hand sends no request, and commits the records
/// stored for the candidate's link.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_of_a_pick_by_hand_asks_no_catalog() {
    let pick = picked_release().await;
    let asked = pick.host.requests();

    let release_id = imported(&pick.handle, &pick.key).await;

    assert_eq!(pick.host.requests(), asked, "the import asks no catalog");
    assert_eq!(
        records_of(&pick.handle, &release_id).await,
        [(Catalog::MusicBrainz, "release-1".to_string())]
    );
    shut_down(pick.handle).await;
}

/// An import of the release a run picked on its own sends no request, though
/// the run read that release only as far as ranking it takes.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_of_an_automatic_match_asks_no_catalog() {
    let fixture = Fixture::importing("import-automatic-match").await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.identify_ready(&dir, "mb-automatic", "rg-automatic").await;
    let asked = fixture.provider.requests();
    let mut events = fixture.import.every_event();

    let import_id = fixture
        .import
        .import_identified(&crate::CandidateKey::folder(&dir))
        .await
        .unwrap()
        .expect_queued();
    let (release_id, _) = await_import_outcome(&mut events, &import_id)
        .await
        .unwrap_or_else(|error| panic!("import failed: {error}"));

    assert_eq!(fixture.provider.requests(), asked, "the import asks no catalog");
    assert_eq!(
        records_of(&fixture.import, &release_id).await,
        [(Catalog::MusicBrainz, "mb-automatic".to_string())]
    );
}

/// A retry of a failed import sends no request either, and commits the stored
/// records.
#[tokio::test(flavor = "multi_thread")]
async fn a_retried_import_asks_no_catalog() {
    let pick = picked_release().await;
    let asked = pick.host.requests();
    let blocked = crate::tests::files::UnopenableFile::block(
        &pick.tmp,
        &pick.tmp.path().join("watched/Album/02 Track.flac"),
    );
    let mut events = pick.handle.every_event();
    let import_id = pick.handle.start_import(&pick.key).await.unwrap().expect_queued();
    await_import_outcome(&mut events, &import_id)
        .await
        .expect_err("a file that does not open fails the import");
    drop(blocked);

    let release_id = imported(&pick.handle, &pick.key).await;

    assert_eq!(pick.host.requests(), asked, "neither import asks a catalog");
    assert_eq!(
        records_of(&pick.handle, &release_id).await,
        [(Catalog::MusicBrainz, "release-1".to_string())]
    );
    shut_down(pick.handle).await;
}

/// Discogs release `70000004` and its MusicBrainz partner `partner` of group
/// `group`, picked for `key`. MusicBrainz answers the partner but not yet its
/// group, so the pick stores the partner short of it.
async fn pick_discogs_with_partner(
    handle: &ImportServiceHandle,
    fakes: &FakeCatalogs,
    key: &crate::CandidateKey,
    partner: &str,
    group: &str,
) {
    handle
        .services
        .catalogs
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    seed_two_track_discogs_release(fakes, "70000004");
    fakes.seed_musicbrainz_release(partner, two_track_mb_release_json(partner, group));
    handle
        .select_candidate_release(
            key.clone(),
            bae_identify::PressingLink {
                record: LookupRef::new(LookupCatalog::Discogs, "70000004"),
                partners: vec![LookupRef::new(LookupCatalog::MusicBrainz, partner)],
            },
            crate::CatalogApplySteps::unread(),
        )
        .await
        .unwrap();
}

/// The import needs no catalog: with each of them unreachable and Discogs with
/// no key, it lands with the records the pick stored.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_works_with_each_catalog_unreachable() {
    let archive = bae_util::http::serve_not_found().await;
    let http = bae_util::http::Http::for_test().serve("coverartarchive.org", &archive);
    let fakes = FakeCatalogs::over(http.clone());
    let StoredCandidate { handle, db, key, tmp: _tmp, .. } =
        picked_stored_candidate_with(fakes.providers(), http).await;
    pick_discogs_with_partner(&handle, &fakes, &key, "partner-release", "partner-group").await;
    handle.services.catalogs.clear_discogs_key().await.unwrap();
    shut_down(handle).await;

    let offline = crate::tests::import::TestImport::new(
        db,
        FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
        std::sync::Arc::new(coven::SystemClock),
        std::sync::Arc::new(coven::UuidIds),
        bae_diagnostics::Diagnostics::noop(),
    );
    let handle = offline.start().await.unwrap();

    let release_id = imported(&handle, &key).await;

    assert_eq!(
        records_of(&handle, &release_id).await,
        [
            (Catalog::MusicBrainz, "partner-release".to_string()),
            (Catalog::Discogs, "70000004".to_string()),
        ]
    );
    shut_down(handle).await;
}

/// The records stored for the link choose the library album: a pick read from
/// Discogs joins the album that only its MusicBrainz partner's release group
/// names.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_joins_the_library_album_its_stored_links_name() {
    let archive = bae_util::http::serve_not_found().await;
    let http = bae_util::http::Http::for_test().serve("coverartarchive.org", &archive);
    let fakes = FakeCatalogs::over(http.clone());
    let (parts, db, tmp) = setup_test_import_with(fakes.providers(), http).await;
    let tables = crate::tables::ImportTables::new(db);
    let (first, first_key, _) = unscanned_candidate(&tables, &tmp, "First").await;
    let (second, second_key, _) = unscanned_candidate(&tables, &tmp, "Second").await;
    rescan_all_into(&tables, &[first, second]).await;
    let handle = parts.start().await.unwrap();
    for key in [&first_key, &second_key] {
        handle.select_candidate_file_tags(key.clone()).await.unwrap();
    }
    fakes.seed_musicbrainz_release(
        "first-release",
        two_track_mb_release_json("first-release", "shared-group"),
    );
    pick_mb(&handle, &first_key, "first-release").await;
    pick_discogs_with_partner(&handle, &fakes, &second_key, "second-release", "shared-group").await;

    let first_release = imported(&handle, &first_key).await;
    let second_release = imported(&handle, &second_key).await;

    let records = &handle.services.records;
    let album_of = async |release: &str| {
        records.find_release_by_id(release).await.unwrap().expect("the release is stored").album_id
    };
    assert_eq!(album_of(&second_release).await, album_of(&first_release).await);
    shut_down(handle).await;
}

/// What the import writes is the draft, and the records its link claims as they
/// are stored: the release stored again after it was applied, its tracklist and
/// credits changed by its editors, changes nothing the candidate imports but
/// those records.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_stored_again_after_apply_changes_nothing_the_draft_imports() {
    // The pick offers the group's album address, which the archive holds no
    // image at.
    let archive = bae_util::http::serve_not_found().await;
    let http = bae_util::http::Http::for_test().serve("coverartarchive.org", &archive);
    let fakes = FakeCatalogs::over(http.clone());
    let (parts, db, tmp) = setup_test_import_with(fakes.providers(), http).await;
    let tables = crate::tables::ImportTables::new(db);
    let (first, key, _) = unscanned_candidate(&tables, &tmp, "First").await;
    let (second, second_key, _) = unscanned_candidate(&tables, &tmp, "Second").await;
    rescan_all_into(&tables, &[first, second]).await;
    let handle = parts.start().await.unwrap();
    let in_group = |mut release: serde_json::Value| {
        release["release-group"] = serde_json::json!({ "id": "edited-group" });
        release.to_string()
    };
    // MusicBrainz answers the release but not its release group yet, so the
    // pick's read of the group fails.
    fakes.seed_musicbrainz_release(
        "edited-release",
        in_group(mb_release_with_works(
            "edited-release",
            "edited-release",
            &["First Track", "Second Track"],
            &[1_000, 1_000],
        )),
    );
    pick_mb(&handle, &key, "edited-release").await;

    // The catalog's editors retitle the tracks and credit other composers, and
    // the group now answers. A pick of the same release for another folder
    // reads it again and stores that read over the copy applied to the first.
    fakes.seed_musicbrainz_release(
        "edited-release",
        in_group(mb_release_with_works(
            "edited-release",
            "changed",
            &["Changed One", "Changed Two"],
            &[1_000, 1_000],
        )),
    );
    fakes.seed_musicbrainz_release_group(
        "edited-group",
        serde_json::json!({
            "id": "edited-group",
            "relations": [{ "url": { "resource": "https://www.allmusic.com/album/mw333" } }],
        })
        .to_string(),
    );
    pick_mb(&handle, &second_key, "edited-release").await;

    let release_id = imported(&handle, &key).await;
    let written = handle.services.records.track_sources_for_test(&release_id).await.unwrap();
    let records = records_of(&handle, &release_id).await;
    shut_down(handle).await;

    assert!(
        records.contains(&(Catalog::AllMusic, "mw333".to_string())),
        "the import commits the records stored now: {records:?}"
    );
    assert_eq!(
        written,
        [
            (
                "First Track".to_string(),
                vec!["edited-release-composer-1".to_string()],
                vec!["edited-release-work-1".to_string()],
            ),
            (
                "Second Track".to_string(),
                vec!["edited-release-composer-2".to_string()],
                vec!["edited-release-work-2".to_string()],
            ),
        ]
    );
}

/// An import reads none of its linked releases again: what a catalog answers
/// since the pick is not committed.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_commits_nothing_its_catalogs_answer_after_the_pick() {
    // The pick offers the partner's album address, which the archive holds
    // no image at.
    let archive = bae_util::http::serve_not_found().await;
    let http = bae_util::http::Http::for_test().serve("coverartarchive.org", &archive);
    let fakes = FakeCatalogs::over(http.clone());
    let (handle, _tmp, key, _hash) = pane_fixture_with(fakes.providers(), http).await;
    pick_discogs_with_partner(&handle, &fakes, &key, "partner-release", "partner-group").await;
    // The group now answers, naming its album on AllMusic.
    fakes.seed_musicbrainz_release_group(
        "partner-group",
        serde_json::json!({"id":"partner-group","relations":[{"url":{"resource":"https://www.allmusic.com/album/mw222"}}]}).to_string(),
    );

    let release_id = imported(&handle, &key).await;
    let records = records_of(&handle, &release_id).await;
    shut_down(handle).await;

    assert_eq!(
        records,
        [
            (Catalog::MusicBrainz, "partner-release".to_string()),
            (Catalog::Discogs, "70000004".to_string()),
        ]
    );
}
