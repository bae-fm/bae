//! The download queue: who a write queues, what a download stores and leaves
//! queued, and which person comes next.

use super::*;
use crate::records::identity_merges::{merge_person_on, PersonMerge};
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::person_fill::{FilledMemberships, PersonFill};
use bae_catalogs::person_sources::CatalogMembership;

const FIRST: &str = "1a000000-0000-4000-8000-000000000001";
const SECOND: &str = "2b000000-0000-4000-8000-000000000002";
const NO_RECORD: &str = "3c000000-0000-4000-8000-000000000003";
const ALBUM: &str = "4d000000-0000-4000-8000-000000000004";
const RELEASE: &str = "5e000000-0000-4000-8000-000000000005";

/// Two artists who link Discogs records, one who links none, and a release of
/// an album the second is credited on.
async fn library() -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new()
        .artist(FIRST, "First")
        .catalog_ids(FIRST, Some("d1"), None)
        .artist(SECOND, "Second")
        .catalog_ids(SECOND, Some("d2"), None)
        .artist(NO_RECORD, "Third")
        .album(ALBUM, "Album Title", None, &[SECOND])
        .release(ALBUM, RELEASE)
        .write(&records)
        .await;
    (records, temp)
}

/// Queue as a write does that credits `credited` and gives `given` of them a
/// record, at the minute `minute`.
async fn queue(records: &Records, credited: &[&str], given: &[&str], minute: u8) {
    let ids = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    let (credited, given) = (ids(credited), ids(given));
    let at = bae_util::timestamp::parse_rfc3339(&format!("2026-01-01T00:{minute:02}:00Z"))
        .expect("an RFC 3339 time");
    records
        .store
        .write(move |sql| -> Result<(), DbError> {
            let credited: Vec<&str> = credited.iter().map(String::as_str).collect();
            let given: Vec<&str> = given.iter().map(String::as_str).collect();
            queue_people_on(&sql, &credited, &given, at)
        })
        .await
        .unwrap();
}

async fn next(records: &Records, open: &[&str], waiting: &[&str]) -> Option<(String, bool)> {
    let ids = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    let next = records.next_download(&ids(open), &ids(waiting)).await.unwrap();
    next.map(|(download, awaited)| (download.person_id, awaited))
}

/// Download the next person, the sources giving `fetched`.
async fn download_next(records: &Records, fetched: FetchedPerson) {
    let (download, _) = records.next_download(&[], &[]).await.unwrap().expect("one is queued");
    records.store_download(&download, fetched).await.unwrap();
}

/// A write queues the people it credits who link a record, in the order of
/// their first queuing.
#[tokio::test]
async fn a_write_queues_the_people_it_credits_who_link_a_record() {
    let (records, _temp) = library().await;

    queue(&records, &[SECOND, NO_RECORD], &[], 1).await;
    queue(&records, &[FIRST, SECOND], &[], 2).await;

    assert_eq!(records.queued_downloads_for_test().await, [SECOND, FIRST]);
}

/// A person whose sources gave everything is downloaded, and a later credit
/// queues them no more; giving them a record queues them again.
#[tokio::test]
async fn a_downloaded_person_is_queued_again_only_by_a_new_record() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;

    download_next(&records, FetchedPerson::default()).await;
    queue(&records, &[FIRST], &[], 2).await;
    assert!(records.queued_downloads_for_test().await.is_empty());

    queue(&records, &[FIRST], &[FIRST], 3).await;
    assert_eq!(records.queued_downloads_for_test().await, [FIRST]);
}

/// A person a source kept something back from stays queued, behind the
/// others.
#[tokio::test]
async fn a_person_a_source_kept_something_from_moves_to_the_queues_end() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;
    queue(&records, &[SECOND], &[], 2).await;

    download_next(&records, FetchedPerson { unanswered: true, ..FetchedPerson::default() }).await;

    assert_eq!(records.queued_downloads_for_test().await, [SECOND, FIRST]);
}

/// The people credited on a release whose details are open come first, and a
/// person waiting out a backoff is passed over.
#[tokio::test]
async fn the_people_of_an_open_release_come_first() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;
    queue(&records, &[SECOND], &[], 2).await;

    assert_eq!(next(&records, &[], &[]).await, Some((FIRST.to_string(), false)));
    assert_eq!(next(&records, &[RELEASE], &[]).await, Some((SECOND.to_string(), true)));
    assert_eq!(next(&records, &[RELEASE], &[SECOND]).await, Some((FIRST.to_string(), false)));
    assert_eq!(next(&records, &[], &[FIRST, SECOND]).await, None);
}

/// A queued person merged into another downloads for the survivor, and the
/// download takes both off the queue.
#[tokio::test]
async fn a_merged_persons_download_fills_the_survivor() {
    let (records, _temp) = library().await;
    queue(&records, &[SECOND], &[], 1).await;
    records
        .link_person_catalog_record(FIRST, bae_catalogs::catalog::LookupCatalog::Discogs, "d1")
        .await
        .unwrap();
    queue(&records, &[FIRST], &[], 2).await;
    records
        .store
        .call(|sql| {
            merge_person_on(
                sql,
                &PersonMerge {
                    survivor: FIRST,
                    absorbed: SECOND,
                    discogs_artist_id: Some("d1"),
                    musicbrainz_artist_id: None,
                    sort_name: None,
                },
            )
        })
        .await
        .unwrap();

    assert_eq!(next(&records, &[], &[]).await, Some((FIRST.to_string(), false)));
    download_next(&records, FetchedPerson::default()).await;

    assert!(records.queued_downloads_for_test().await.is_empty());
}

/// A member the library lacked joins it with a name and a record, and is
/// queued when a release credits them.
#[tokio::test]
async fn a_member_who_joins_the_library_is_queued_only_once_credited() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;
    let member = CatalogMembership {
        catalog: bae_catalogs::catalog::LookupCatalog::Discogs,
        id: "d9".to_string(),
        name: "Member".to_string(),
        instruments: Vec::new(),
    };
    let memberships = FilledMemberships { members: Some(vec![member.clone()]), bands: None };
    let fill = PersonFill { memberships, ..PersonFill::default() };

    download_next(&records, FetchedPerson { fill, ..FetchedPerson::default() }).await;
    assert!(records.queued_downloads_for_test().await.is_empty());

    let joined = records
        .find_or_create_people(&[DbPerson {
            discogs_artist_id: Some(member.id),
            ..crate::test_fixtures::credit(&member.name)
        }])
        .await
        .unwrap();
    queue(&records, &[joined[0].as_str()], &[], 2).await;
    assert_eq!(records.queued_downloads_for_test().await, joined);
}
