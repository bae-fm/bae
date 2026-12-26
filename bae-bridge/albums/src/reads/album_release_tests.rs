//! The release the album page shows: which release it is, what its edition
//! line names, how many pictures its gallery opens on and whether the page
//! offers playback.

use super::find_album_release;
use crate::types::BridgeAlbumDetailRequest;
use crate::types::BridgeReleasePlayability;
use bae_bridge_shared::BridgeFactTerm;
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::LookupRef;
use bae_records::test_fixtures::aggregate_ordering::{aggregate_db, insert_file};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{test_records, ALBUM_A, RELEASE_B, RELEASE_Z};
use bae_store::test_fixtures::temp_db;
use bae_util::content_type::ContentType;

const ALBUM: &str = "00000000-0000-4000-8000-000000000010";
const RELEASE: &str = "00000000-0000-4000-8000-000000000011";

fn request(chosen: Option<&str>, track: Option<&str>) -> BridgeAlbumDetailRequest {
    BridgeAlbumDetailRequest {
        album_id: ALBUM_A.to_string(),
        chosen_release_id: chosen.map(str::to_string),
        track_id: track.map(str::to_string),
    }
}

/// An album of 1992 with one release of `year`.
async fn year_db(year: i32) -> (bae_store::Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .album(ALBUM, "Album Title", Some(1992), &[])
        .release(ALBUM, RELEASE)
        .edit(|rows| rows.releases[0].pressing.typed.year = Some(year))
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

async fn shown_in(db: &bae_store::Store) -> crate::types::BridgeRelease {
    find_album_release(db, &BridgeAlbumDetailRequest::album(ALBUM.to_string()))
        .await
        .unwrap()
        .expect("the album has a release")
}

/// The page shows the release its request chose while the album holds it, and
/// the primary release otherwise.
#[tokio::test]
async fn the_page_shows_the_chosen_release_or_the_primary_one() {
    let (db, _temp) = aggregate_db(bae_app_base::SCHEMA).await;
    let shown = |request| {
        let db = db.clone();
        async move { find_album_release(&db, &request).await.unwrap().expect("a release").id }
    };

    assert_eq!(shown(request(Some(RELEASE_B), None)).await, RELEASE_B);
    assert_eq!(shown(request(None, None)).await, RELEASE_Z);
    assert_eq!(shown(request(Some("release-of-no-album"), None)).await, RELEASE_Z);
}

/// The album page reads the release in one statement.
#[tokio::test]
async fn the_release_read_is_one_statement() {
    let (db, _temp) = aggregate_db(bae_app_base::SCHEMA).await;
    let log = db.record_statements_for_test().await.unwrap();

    find_album_release(&db, &request(None, None)).await.unwrap().expect("a release");

    assert_eq!(log.take().len(), 1);
}

/// A release the library does not hold gives no release, and a release the
/// read follows goes when its album's last release is deleted.
#[tokio::test]
async fn a_deleted_release_delivers_absence() {
    let (db, _temp) = bae_records::test_fixtures::live_query::live_db(bae_app_base::SCHEMA).await;
    let mut live = super::subscribe_album_release(&db);
    live.requests()
        .set(Some(BridgeAlbumDetailRequest::album(
            bae_records::test_fixtures::live_query::ALBUM_ID.to_string(),
        )))
        .unwrap();
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert!(first.is_some());

    bae_records::test_fixtures::delete_release(
        &test_records(&db),
        bae_records::test_fixtures::live_query::RELEASE_ID,
    )
    .await;
    let deleted = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, live.next_inline())
        .await
        .expect("deleting the album's one release reruns the release")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
}

fn years_of(terms: &[BridgeFactTerm]) -> Vec<i32> {
    terms
        .iter()
        .filter_map(|term| match term {
            BridgeFactTerm::Year { year } => Some(*year),
            _ => None,
        })
        .collect()
}

/// A line about the pressing names its year only when it differs from the
/// album's, which is shown above it.
macro_rules! an_edition_line_names_the_releases_year_only_when_it_differs {
    ($($name:ident: $year:expr => $named:expr;)*) => {$(
        #[tokio::test]
        async fn $name() {
            let (db, _tmp) = year_db($year).await;
            let shown = shown_in(&db).await;
            assert_eq!(years_of(&shown.edition_terms), $named);
        }
    )*};
}

an_edition_line_names_the_releases_year_only_when_it_differs! {
    a_release_of_another_year_than_its_albums_names_it: 2001 => [2001];
    a_release_of_its_albums_year_names_none: 1992 => Vec::<i32>::new();
}

/// The release's gallery opens on its image files, and on its cover too when
/// the cover is none of them.
mod gallery_item_count {
    use super::*;
    use bae_records::test_fixtures::write_cover;

    async fn db_with_two_images() -> (bae_store::Store, [bae_util::test_files::TestFolder; 2]) {
        let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
        RecordsFixture::new()
            .album(ALBUM, "Album Title", None, &[])
            .release(ALBUM, RELEASE)
            .write(&test_records(&db))
            .await;
        let files = bae_util::test_files::TestFolder::new();
        for name in ["back.jpg", "front.jpg"] {
            insert_file(
                &db,
                &files,
                bae_records::NewReleaseFile::new(
                    RELEASE,
                    name,
                    ContentType::Jpeg,
                    bae_records::ReleaseFileRole::Artwork,
                    bae_util::test_ids::test_uuid(name),
                    time::UtcDateTime::now(),
                ),
                1,
            )
            .await;
        }
        (db, [tmp, files])
    }

    #[tokio::test]
    async fn a_cover_with_a_picture_of_its_own_is_a_slot_beside_the_image_files() {
        let (db, _tmp) = db_with_two_images().await;
        write_cover(&test_records(&db), RELEASE, "saved cover").await;

        assert_eq!(shown_in(&db).await.gallery_item_count, 3);
    }

    #[tokio::test]
    async fn a_cover_made_from_an_image_file_is_that_files_slot() {
        let (db, _tmp) = db_with_two_images().await;
        test_records(&db)
            .write_cover(bae_records::NewCover {
                picture: bae_records::NewCoverPicture::ReleaseFile {
                    file_id: bae_util::test_ids::test_uuid("front.jpg"),
                },
                ..bae_records::test_fixtures::test_cover(RELEASE, b"copy")
            })
            .await
            .unwrap();

        assert_eq!(shown_in(&db).await.gallery_item_count, 2);
    }

    #[tokio::test]
    async fn a_release_with_no_cover_has_a_slot_for_each_image_file() {
        let (db, _tmp) = db_with_two_images().await;

        assert_eq!(shown_in(&db).await.gallery_item_count, 2);
    }
}

/// The page that the release's Discogs data notice opens, for a release whose
/// values came from `values_page`, with a record of release `7` on `record` and
/// a cover from `cover`. The album page and Details give the same one.
async fn notice_page(
    values_page: Option<&str>,
    record: LookupCatalog,
    cover: Catalog,
) -> Option<String> {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .album(ALBUM, "Album Title", Some(1992), &[])
        .release(ALBUM, RELEASE)
        .edit(|rows| {
            rows.releases[0].discogs_page = values_page.map(|page| url::Url::parse(page).unwrap())
        })
        .write(&test_records(&db))
        .await;
    let records = test_records(&db);
    let record =
        bae_catalogs::records::ReleaseRecord::of_lookup(&LookupRef::new(record, "7"), None);
    records.insert_release_records(RELEASE, &[record]).await.unwrap();
    records
        .write_cover(bae_records::NewCover {
            picture: bae_records::NewCoverPicture::Original {
                bytes: b"copy".to_vec(),
                catalog: cover,
                url: "https://example.com/cover.jpg".to_string(),
            },
            ..bae_records::test_fixtures::test_cover(RELEASE, b"copy")
        })
        .await
        .unwrap();

    let shown = shown_in(&db).await.discogs_page;
    let mut details = crate::reads::release_details::subscribe_release_details(&db);
    details.requests().set(Some(RELEASE.to_string())).unwrap();
    let details = details.next_inline().await.unwrap().result.unwrap().unwrap();
    assert_eq!(details.head.discogs_page, shown);
    shown.map(String::from)
}

#[tokio::test]
async fn a_release_s_notice_opens_the_page_its_values_came_from() {
    let master = "https://www.discogs.com/master/9";
    let page = notice_page(Some(master), LookupCatalog::Discogs, Catalog::Discogs).await;
    assert_eq!(page.as_deref(), Some(master));
}

#[tokio::test]
async fn a_cover_from_discogs_opens_the_release_s_discogs_record() {
    let page = notice_page(None, LookupCatalog::Discogs, Catalog::Discogs).await;
    assert_eq!(page.as_deref(), Some("https://www.discogs.com/release/7"));
}

#[tokio::test]
async fn a_discogs_record_and_no_value_from_discogs_shows_no_notice() {
    assert_eq!(notice_page(None, LookupCatalog::Discogs, Catalog::MusicBrainz).await, None);
}

#[tokio::test]
async fn a_cover_from_discogs_without_a_discogs_record_shows_no_notice() {
    assert_eq!(notice_page(None, LookupCatalog::MusicBrainz, Catalog::Discogs).await, None);
}

/// The page offers playback exactly for a release this device can play: one
/// whose audio only another device holds offers none and names that device.
#[test]
fn a_release_on_another_device_offers_no_playback() {
    const PLAYS_HERE: &str = "5a1c0a52-0a3c-4c3e-9d0f-1d2b3c4d5e01";
    const ELSEWHERE: &str = "5a1c0a52-0a3c-4c3e-9d0f-1d2b3c4d5e02";
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let dir = bae_util::test_files::TestFolder::new();
        let (a, b) = (devices.a(), devices.b());
        RecordsFixture::new()
            .album(ALBUM_A, "Album Title", None, &[])
            .release(ALBUM_A, PLAYS_HERE)
            .release(ALBUM_A, ELSEWHERE)
            .write(&test_records(a))
            .await;
        devices.converge_rows(bae_records::test_fixtures::library_rows::every_release).await;
        bae_records::test_fixtures::storage_listing::import_file(
            b,
            &dir,
            PLAYS_HERE,
            "here.flac",
            ContentType::Flac,
        )
        .await;
        bae_records::test_fixtures::storage_listing::import_file(
            a,
            &dir,
            ELSEWHERE,
            "there.flac",
            ContentType::Flac,
        )
        .await;
        devices.converge_rows(bae_records::test_fixtures::library_rows::every_release_file).await;
        devices.converge_rows(bae_records::test_fixtures::library_rows::every_coven_file_id).await;

        let here = find_album_release(b, &request(Some(PLAYS_HERE), None)).await.unwrap().unwrap();
        assert!(here.offers_playback);
        assert_eq!(here.playability, BridgeReleasePlayability::Playable);
        let there = find_album_release(b, &request(Some(ELSEWHERE), None)).await.unwrap().unwrap();
        assert!(!there.offers_playback);
        assert!(matches!(there.playability, BridgeReleasePlayability::OnOtherDevice { .. }));
    });
}

/// Reading what the album page shows of a long release takes work in proportion
/// to its tracks and files: a bound a few times the steps the read takes on 40
/// tracks, and far under what a read that goes over every file or credit once
/// for each of them takes.
#[tokio::test]
async fn a_long_release_reads_in_proportion_to_its_length() {
    use bae_records::test_fixtures::long_release::{
        write_long_release, MANY_CREDITS_ALBUM, MANY_CREDITS_RELEASE,
    };
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    write_long_release(&db, &tmp, 40).await;
    let work = db.track_work_for_test().await.unwrap();

    work.take();
    let shown =
        find_album_release(&db, &BridgeAlbumDetailRequest::album(MANY_CREDITS_ALBUM.to_string()))
            .await
            .unwrap()
            .expect("the album has a release");
    let page_steps = work.take().app_read_steps;

    assert_eq!(shown.id, MANY_CREDITS_RELEASE);
    assert!(page_steps < 5_000, "the page took {page_steps} steps");
}

/// A release with no name is named by its year and media, and the name the
/// person gave it comes before them.
macro_rules! a_release_is_named_by {
    ($($name:ident: $given:expr => $expected:expr;)*) => {$(
        #[tokio::test]
        async fn $name() {
            let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
            let cds = bae_types::pressing::made_of(bae_types::pressing::Medium::Cd, 2);
            RecordsFixture::new()
                .album(ALBUM, "Album Title", None, &[])
                .release(ALBUM, RELEASE)
                .edit(|rows| {
                    rows.releases[0].release_name = $given;
                    rows.releases[0].pressing.typed.year = Some(2024);
                    rows.releases[0].pressing.facts = cds.clone();
                })
                .write(&test_records(&db))
                .await;

            let expected: fn(Vec<bae_types::pressing::MediaCount>) -> bae_records::ReleaseName =
                $expected;

            assert_eq!(shown_in(&db).await.name, crate::types::BridgeReleaseName::from(expected(cds.media)));
        }
    )*};
}

a_release_is_named_by! {
    its_year_and_media_when_it_has_no_name: None =>
        |media| bae_records::ReleaseName::Described { year: Some(2024), media };
    the_name_the_person_gave_it: Some("Deluxe Edition".to_string()) =>
        |_| bae_records::ReleaseName::Named("Deluxe Edition".to_string());
}

/// The release's cover carries the cover's version: none before a cover is
/// stored, and another once new bytes replace it, which is what makes the
/// apps load the cover again.
#[tokio::test]
async fn the_release_s_cover_is_versioned_and_moves_on_overwrite() {
    let (db, _temp) = year_db(1992).await;
    let records = test_records(&db);
    assert!(shown_in(&db).await.cover.is_none());

    bae_records::test_fixtures::write_cover(&records, RELEASE, "cover").await;
    let before = shown_in(&db).await.cover.expect("the cover is stored");
    assert_eq!(before.id, RELEASE);

    bae_records::test_fixtures::write_cover(&records, RELEASE, "replacement cover").await;
    let after = shown_in(&db).await.cover.expect("the cover is stored");
    assert_ne!(before.version, after.version);
}

/// A peer's device can have stored a file whose name is a path-traversal
/// token. The page reads such a release without following the name, and shows
/// no cover for it.
#[tokio::test]
async fn a_traversal_filename_from_a_peer_reads_as_an_image_file() {
    let (db, _temp) = year_db(1992).await;
    let files = bae_util::test_files::TestFolder::new();
    insert_file(
        &db,
        &files,
        bae_records::NewReleaseFile::new(
            RELEASE,
            "../../etc/y",
            ContentType::Jpeg,
            bae_records::ReleaseFileRole::Artwork,
            bae_util::test_ids::test_uuid("traversal"),
            time::UtcDateTime::now(),
        ),
        5,
    )
    .await;

    let shown = shown_in(&db).await;

    assert!(shown.cover.is_none(), "there is no cover row, so no cover");
    assert_eq!(shown.gallery_item_count, 1);
}
