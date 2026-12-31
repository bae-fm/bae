//! An update of one catalog while requests run, and an update that fails.

use crate::common::{
    known_musicbrainz, mbid, Kind, MusicBrainzData, Objects, PointerFault, Test, COPY, PRIMARY,
};
use bae_catalog_job::{CatalogName, Outcome, UpdateError, GRACE};
use bae_catalog_service::format::{File, Manifest};
use coven::Clock as _;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tokio::sync::OnceCell;

const RELEASE: &str = r#"<release id="1"><artists><artist><id>1</id><name>Artist</name></artist></artists><title>Discogs Title</title><released>2000</released></release>"#;

/// One release named `edition`, as its title and its track's.
fn edition(edition: &str) -> MusicBrainzData {
    let mut data = MusicBrainzData::default();
    data.kinds();
    data.artist(1, edition);
    data.label(1, "Label Records");
    data.release(1, edition, 1, 1, "");
    data.disc(1, 1, 1, "abcdefghijklmnopqrstuvwxy12-");
    data.listed_artist(1);
    data
}

/// The release's title and its artist's name, which one version states alike.
async fn title_and_artist(test: &Test) -> (String, String) {
    let path = format!("/ws/2/release/{}", mbid(Kind::Release, 1));
    let (status, _, body) = test.ask(&path).await;
    assert_eq!(status, 200, "{body}");
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    (text(&body["title"]), text(&body["artist-credit"][0]["name"]))
}

fn pointer(test: &Test, catalog: &str) -> Vec<u8> {
    let key = (PRIMARY.to_string(), format!("v1/{catalog}/current"));
    test.cloud.objects.lock().unwrap()[&key].clone()
}

fn keys_of_both_copies(test: &Test) -> Vec<String> {
    test.keys(PRIMARY, "").into_iter().chain(test.keys(COPY, "")).collect()
}

/// The buckets of a service on the version `First`, published once for this
/// file's tests.
async fn first_version() -> &'static Objects {
    static FIRST: OnceCell<Objects> = OnceCell::const_new();
    FIRST
        .get_or_init(|| async {
            let test = Test::start().await;
            test.publish_musicbrainz(&edition("First")).await;
            test.objects()
        })
        .await
}

/// A service on the version `First`, whose dump is still the newest.
async fn on_the_first_version() -> Test {
    let test = Test::over(first_version().await).await;
    test.musicbrainz_dump("20260101-000000", &edition("First"));
    test
}

/// A service on the version `First`, and a newer dump `Second` published.
async fn with_a_newer_dump() -> Test {
    let test = on_the_first_version().await;
    test.musicbrainz_dump("20260201-000000", &edition("Second"));
    test
}

/// What a job killed while it uploaded leaves.
fn leave_an_upload(test: &Test) {
    let left = (COPY.to_string(), "v1/musicbrainz/20251231-at-1/documents.0".to_string());
    test.cloud.objects.lock().unwrap().insert(left, b"part".to_vec());
}

#[expect(clippy::disallowed_methods, reason = "the job's work folder, which no library holds")]
fn exists(path: &std::path::Path) -> bool {
    path.exists()
}

fn both(value: &str) -> (String, String) {
    (value.to_string(), value.to_string())
}

#[tokio::test]
async fn an_update_switches_a_running_worker_to_a_whole_new_version() {
    let test = with_a_newer_dump().await;
    test.publish_discogs("", RELEASE).await;
    // The Worker has read the first version's pointer and indexes.
    assert_eq!(title_and_artist(&test).await, both("First"));
    let discogs = pointer(&test, "discogs");

    // The job waits before it removes the version it switched from. A request
    // during the wait is answered from the version its pointer named.
    test.job_clock.hold_waits();
    let begun = test.cloud.time.sleeps_begun();
    let update = test.update(CatalogName::MusicBrainz);
    tokio::pin!(update);
    let (_, end) = tokio::select! {
        waiting = test.cloud.time.sleep_begun_after(begun) => waiting,
        outcome = &mut update => panic!("the update ended without a wait: {outcome:?}"),
    };
    assert_eq!(title_and_artist(&test).await, both("First"));
    // The Worker's pointer is old after the wait.
    test.cloud.time.advance(end - test.cloud.time.elapsed());
    let outcome = update.await.unwrap();

    assert!(matches!(outcome, Outcome::Switched(version) if version.starts_with("20260201")));
    assert_eq!(test.job_clock.waited(), [GRACE]);
    assert_eq!(title_and_artist(&test).await, both("Second"));
    assert_eq!(pointer(&test, "discogs"), discogs);
    let (status, _, _) = test.ask("/releases/1").await;
    assert_eq!(status, 200);
    // The first version is gone from each copy.
    for bucket in [PRIMARY, COPY] {
        let keys = test.keys(bucket, "v1/musicbrainz/");
        assert!(keys.iter().all(|key| !key.contains("20260101")), "{keys:?}");
    }
    assert_eq!(test.reports(), "");
}

#[tokio::test]
async fn the_dump_the_service_is_on_is_not_built_again() {
    let test = on_the_first_version().await;
    let before = test.objects();

    assert_eq!(test.update(CatalogName::MusicBrainz).await.unwrap(), Outcome::UpToDate);
    assert_eq!(test.objects(), before);
}

/// The buckets a request from near the European copy reads, the first read being
/// the pointer's.
async fn buckets_read_from_europe(objects: &Objects) -> Vec<String> {
    let test = Test::over(objects).await;
    *test.cloud.near.lock().unwrap() = Some("weur");
    assert_eq!(title_and_artist(&test).await, both("First"));
    let read_from = test.cloud.read_from.lock().unwrap().clone();
    read_from
}

#[tokio::test]
async fn a_request_reads_the_pointer_from_the_primary_and_the_data_from_the_near_copy() {
    let read_from = buckets_read_from_europe(first_version().await).await;

    assert_eq!(read_from[0], PRIMARY);
    assert!(read_from[1..].iter().all(|bucket| bucket == COPY), "{read_from:?}");
}

#[tokio::test]
async fn a_copy_that_was_removed_builds_nothing() {
    let mut test = on_the_first_version().await;
    test.config.copies.pop();

    assert_eq!(test.update(CatalogName::MusicBrainz).await.unwrap(), Outcome::UpToDate);
}

#[tokio::test]
async fn a_copy_that_was_added_is_read_once_the_next_run_has_filled_it() {
    let mut test = Test::start().await;
    let added = test.config.copies.pop().unwrap();
    test.publish_musicbrainz(&edition("First")).await;
    test.config.copies.push(added);
    let read_from = buckets_read_from_europe(&test.objects()).await;
    assert!(read_from.iter().all(|bucket| bucket == PRIMARY), "{read_from:?}");

    test.cloud.time.advance(Duration::from_secs(1));
    let outcome = test.update(CatalogName::MusicBrainz).await.unwrap();

    assert!(matches!(outcome, Outcome::Switched(_)));
    let read_from = buckets_read_from_europe(&test.objects()).await;
    assert!(read_from[1..].iter().all(|bucket| bucket == COPY), "{read_from:?}");
}

#[tokio::test]
async fn each_failed_update_leaves_the_service_as_it_was_and_is_reported() {
    let mut test = with_a_newer_dump().await;
    let before = keys_of_both_copies(&test);
    // The new version lacks a release the job looks up.
    test.config.known.insert("musicbrainz".to_string(), known_musicbrainz(2));

    for _ in 0..2 {
        assert!(test.update(CatalogName::MusicBrainz).await.is_err());
    }

    assert_eq!(keys_of_both_copies(&test), before);
    assert_eq!(title_and_artist(&test).await, both("First"));
    let reports = test.reports();
    assert_eq!(reports.matches("--title").count(), 2, "{reports}");
    assert!(reports.contains("MusicBrainz data failed. The service stays on"), "{reports}");
    assert!(!exists(&test.config.work.join("musicbrainz")));
}

#[tokio::test]
async fn a_storage_call_that_fails_in_passing_is_made_again() {
    let test = with_a_newer_dump().await;
    *test.cloud.busy_calls.lock().unwrap() = 3;

    let outcome = test.update(CatalogName::MusicBrainz).await.unwrap();

    assert!(matches!(outcome, Outcome::Switched(_)));
    assert_eq!(title_and_artist(&test).await, both("Second"));
    assert_eq!(test.reports(), "");
}

/// A write made again may switch long after the first try began, and a Worker
/// may have read the pointer just before.
#[tokio::test]
async fn the_wait_after_a_switch_counts_from_when_the_write_succeeded() {
    let test = with_a_newer_dump().await;
    *test.cloud.pointer_fault.lock().unwrap() = Some(PointerFault::SlowOnce);

    test.update(CatalogName::MusicBrainz).await.unwrap();

    assert_eq!(test.job_clock.waited().last(), Some(&GRACE));
}

#[tokio::test]
async fn a_removal_whose_answer_was_lost_is_done() {
    let test = with_a_newer_dump().await;
    *test.cloud.removal_answers_lost.lock().unwrap() = 1;

    test.update(CatalogName::MusicBrainz).await.unwrap();

    assert_eq!(test.reports(), "");
}

#[tokio::test]
async fn a_look_up_over_the_limit_is_made_again() {
    let test = with_a_newer_dump().await;
    test.cloud.over_limit.lock().unwrap().insert(CatalogName::MusicBrainz, 1);

    test.update(CatalogName::MusicBrainz).await.unwrap();

    assert_eq!(test.job_clock.waited()[0], Duration::from_secs(10));
    assert_eq!(title_and_artist(&test).await, both("Second"));
}

#[tokio::test]
async fn a_download_that_differs_from_its_checksum_fails_the_update() {
    let test = with_a_newer_dump().await;
    let before = keys_of_both_copies(&test);
    test.damage_dump("musicbrainz/20260201-000000/mbdump.tar.bz2");

    let failed = test.update(CatalogName::MusicBrainz).await;

    assert!(matches!(failed, Err(UpdateError::Download(_))), "{failed:?}");
    assert_eq!(keys_of_both_copies(&test), before);
}

#[tokio::test]
async fn a_pointer_that_was_stored_although_its_write_failed_is_a_switch() {
    let test = with_a_newer_dump().await;
    *test.cloud.pointer_fault.lock().unwrap() = Some(PointerFault::AnswerLost);

    let outcome = test.update(CatalogName::MusicBrainz).await.unwrap();

    assert!(matches!(outcome, Outcome::Switched(_)));
    assert_eq!(title_and_artist(&test).await, both("Second"));
    assert_eq!(test.reports(), "");
}

#[tokio::test]
async fn a_pointer_that_was_not_stored_leaves_the_version_before() {
    let test = with_a_newer_dump().await;
    let before = keys_of_both_copies(&test);
    *test.cloud.pointer_fault.lock().unwrap() = Some(PointerFault::NotStored);

    assert!(test.update(CatalogName::MusicBrainz).await.is_err());

    assert_eq!(keys_of_both_copies(&test), before);
    assert_eq!(title_and_artist(&test).await, both("First"));
}

#[tokio::test]
async fn the_upload_stays_when_the_pointer_cannot_be_read_after_its_write_failed() {
    let test = with_a_newer_dump().await;
    *test.cloud.pointer_fault.lock().unwrap() = Some(PointerFault::AnswerLostThenUnreadable);

    assert!(test.update(CatalogName::MusicBrainz).await.is_err());

    assert_eq!(title_and_artist(&test).await, both("Second"));
    let reports = test.reports();
    assert!(reports.contains("couldn't read which version"), "{reports}");
}

#[tokio::test]
async fn a_failure_after_the_switch_is_reported_as_one() {
    let test = with_a_newer_dump().await;
    test.cloud.removals_fail.store(true, Ordering::SeqCst);

    assert!(test.update(CatalogName::MusicBrainz).await.is_err());

    assert_eq!(title_and_artist(&test).await, both("Second"));
    let reports = test.reports();
    assert!(reports.contains("The service is on the new version"), "{reports}");
}

#[tokio::test]
async fn a_run_after_one_that_was_killed_removes_what_it_left() {
    let test = with_a_newer_dump().await;
    leave_an_upload(&test);

    test.update(CatalogName::MusicBrainz).await.unwrap();

    assert_eq!(test.keys(COPY, "v1/musicbrainz/20251231"), Vec::<String>::new());
}

#[tokio::test]
async fn a_removal_waits_out_the_rest_of_the_time_since_the_switch() {
    let test = on_the_first_version().await;
    leave_an_upload(&test);
    test.cloud.time.advance(Duration::from_secs(30));

    test.update(CatalogName::MusicBrainz).await.unwrap();

    assert_eq!(test.job_clock.waited(), [GRACE - Duration::from_secs(30)]);
}

#[tokio::test]
async fn a_removal_long_after_the_switch_does_not_wait() {
    let test = on_the_first_version().await;
    leave_an_upload(&test);
    test.cloud.time.advance(GRACE);

    test.update(CatalogName::MusicBrainz).await.unwrap();

    assert_eq!(test.job_clock.waited(), Vec::<Duration>::new());
    assert_eq!(test.keys(COPY, "v1/musicbrainz/20251231"), Vec::<String>::new());
}

#[tokio::test]
async fn another_formats_objects_stay_until_the_current_format_is_published() {
    let mut test = Test::start().await;
    let other = [
        (PRIMARY.to_string(), "v0/musicbrainz/current".to_string()),
        (COPY.to_string(), "v0/musicbrainz/1/documents.0".to_string()),
    ];
    let discogs = (PRIMARY.to_string(), "v0/discogs/current".to_string());
    for key in other.iter().chain([&discogs]) {
        test.cloud.objects.lock().unwrap().insert(key.clone(), b"old".to_vec());
    }
    test.musicbrainz_dump("20260101-000000", &edition("First"));
    let known = test.config.known.insert("musicbrainz".to_string(), known_musicbrainz(2));
    assert!(test.update(CatalogName::MusicBrainz).await.is_err());
    assert!(other.iter().all(|key| test.objects().contains_key(key)));

    test.config.known.insert("musicbrainz".to_string(), known.unwrap());
    test.update(CatalogName::MusicBrainz).await.unwrap();

    assert!(other.iter().all(|key| !test.objects().contains_key(key)));
    assert!(test.objects().contains_key(&discogs));
}

/// `objects` without the files about people, as a version built before them is.
fn without_people(objects: &Objects) -> Objects {
    let people = [
        File::Artists,
        File::Matches,
        File::Works,
        File::Performances,
        File::Pages,
        File::PeopleKeys,
        File::PeopleLists,
    ]
    .map(File::name);
    let is_people = |key: &str| {
        let object = key.rsplit('/').next().unwrap_or(key);
        object.split_once('.').is_some_and(|(file, _)| people.contains(&file))
    };
    objects
        .iter()
        .filter(|((_, key), _)| !is_people(key))
        .map(|((bucket, key), bytes)| {
            let bytes = if key.ends_with("/manifest.json") {
                let mut manifest: Manifest = serde_json::from_slice(bytes).unwrap();
                manifest.files.retain(|file, _| !people.contains(&file.as_str()));
                serde_json::to_vec(&manifest).unwrap()
            } else {
                bytes.clone()
            };
            ((bucket.clone(), key.clone()), bytes)
        })
        .collect()
}

#[tokio::test]
async fn a_version_without_people_answers_albums_until_its_dump_is_built_again() {
    let test = Test::over(&without_people(first_version().await)).await;
    test.musicbrainz_dump("20260101-000000", &edition("First"));
    let artist = format!("/ws/2/artist/{}?inc=url-rels+artist-rels+aliases", mbid(Kind::Artist, 1));
    let search = "/ws/2/artist?query=artist%3A%22First%22&limit=25";

    assert_eq!(title_and_artist(&test).await, both("First"));
    for path in [artist.as_str(), search] {
        let (status, _, body) = test.ask(path).await;
        assert_eq!(status, 500, "{path}: {body}");
    }
    assert_eq!(title_and_artist(&test).await, both("First"));

    test.cloud.time.advance(Duration::from_secs(1));
    let outcome = test.update(CatalogName::MusicBrainz).await.unwrap();

    assert!(matches!(outcome, Outcome::Switched(_)), "{outcome:?}");
    for path in [artist.as_str(), search] {
        let (status, _, body) = test.ask(path).await;
        assert_eq!(status, 200, "{path}: {body}");
    }
}

#[tokio::test]
async fn a_token_that_cloudflare_refuses_once_is_asked_for_again() {
    let test = with_a_newer_dump().await;
    *test.cloud.refused_tokens.lock().unwrap() = 1;

    let outcome = test.update(CatalogName::MusicBrainz).await.unwrap();

    assert!(matches!(outcome, Outcome::Switched(_)));
    assert_eq!(test.tokens_asked(), 2);
    assert_eq!(test.reports(), "");
}

#[tokio::test]
async fn a_token_that_cloudflare_refuses_twice_fails_with_what_it_says() {
    let test = with_a_newer_dump().await;
    *test.cloud.refused_tokens.lock().unwrap() = 2;

    assert!(test.update(CatalogName::MusicBrainz).await.is_err());

    let reports = test.reports();
    assert!(reports.contains("Authentication error"), "{reports}");
}

#[tokio::test]
async fn a_listing_whose_result_is_null_fails_the_update() {
    let test = with_a_newer_dump().await;
    let before = keys_of_both_copies(&test);
    *test.cloud.null_listings.lock().unwrap() = 1;

    let failed = test.update(CatalogName::MusicBrainz).await;

    assert!(failed.is_err(), "{failed:?}");
    assert_eq!(keys_of_both_copies(&test), before);
}

#[tokio::test]
async fn a_download_whose_connection_breaks_is_made_again() {
    let test = with_a_newer_dump().await;
    test.break_dump("musicbrainz/20260201-000000/SHA256SUMS");
    test.break_dump("musicbrainz/20260201-000000/mbdump.tar.bz2");

    let outcome = test.update(CatalogName::MusicBrainz).await.unwrap();

    assert!(matches!(outcome, Outcome::Switched(_)));
    assert!(test.cloud.breaking.lock().unwrap().is_empty());
    assert_eq!(title_and_artist(&test).await, both("Second"));
}
