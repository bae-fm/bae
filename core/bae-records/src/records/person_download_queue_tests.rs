//! The download queue: who a write queues, what a download stores and leaves
//! queued, and which person comes next.

use super::*;
use crate::records::identity_merges::{merge_person_on, PersonMerge};
use crate::test_fixtures::library::RecordsFixture;
use crate::test_fixtures::person_fills::{picture_ids_of, texts_of};
use bae_catalogs::person_fill::{
    BioSource, FetchedPicture, FilledBio, FilledMemberships, FilledText, PersonFill,
};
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

async fn next(records: &Records, pages: &[&str], open: &[&str]) -> Option<(String, Turn)> {
    let ids = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    let next = records.next_download(&ids(pages), &ids(open)).await.unwrap();
    next.map(|(download, turn)| (download.person_id, turn))
}

/// Download the next person, the sources giving `fetched`.
async fn download_next(records: &Records, fetched: FetchedPerson) {
    let (download, _) = records.next_download(&[], &[]).await.unwrap().expect("one is queued");
    let retry_at = fetched.unanswered.then_some(1_000);
    records.store_download(&download, fetched, retry_at).await.unwrap();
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
/// others, and is asked about once their wait ends.
#[tokio::test]
async fn a_person_a_source_kept_something_from_moves_to_the_queues_end() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;
    queue(&records, &[SECOND], &[], 2).await;

    download_next(&records, FetchedPerson { unanswered: true, ..FetchedPerson::default() }).await;

    assert_eq!(records.queued_downloads_for_test().await, [SECOND, FIRST]);
    download_next(&records, FetchedPerson::default()).await;
    assert_eq!(next(&records, &[], &[]).await, None);
    records.end_due_retries(999).await.unwrap();
    assert_eq!(next(&records, &[], &[]).await, None);
    records.end_due_retries(1_000).await.unwrap();
    assert_eq!(next(&records, &[], &[]).await, Some((FIRST.to_string(), Turn::Queue)));
}

/// What a person removed while a source was down stays removed: a later
/// download gives no part of their data twice.
#[tokio::test]
async fn what_a_person_removed_between_two_downloads_stays_removed() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;
    let text = FilledText {
        language: "en".to_string(),
        bio: Some(FilledBio { text: "A bio.".to_string(), source: BioSource::Discogs }),
        links: vec!["https://example.test/a".to_string()],
    };
    let fill = PersonFill {
        texts: vec![text],
        other_names: vec!["Another Name".to_string()],
        ..PersonFill::default()
    };
    let picture = FetchedPicture {
        source_url: "https://img.example.test/a.jpg".to_string(),
        jpeg: vec![1, 2, 3],
    };
    let fetched = FetchedPerson { fill, picture: Some(picture), ..FetchedPerson::default() };
    download_next(&records, FetchedPerson { unanswered: true, ..fetched.clone() }).await;
    records.end_due_retries(1_000).await.unwrap();

    let name = crate::credits::OtherName::of("Another Name");
    let edit = crate::PersonEdit {
        name_changes: std::collections::BTreeMap::from([(name.key, crate::NameChange::Remove)]),
        texts: vec![crate::LanguageTextEdit {
            language: "en".to_string(),
            bio: Some(crate::BioEdit { text: String::new(), picked: None }),
            links: Some(crate::LinksEdit { urls: Vec::new(), source: None }),
        }],
        ..crate::PersonEdit::default()
    };
    records.edit_person(FIRST, edit).await.unwrap();
    for picture_id in picture_ids_of(&records.store, FIRST).await {
        records.remove_person_picture(FIRST, &picture_id).await.unwrap();
    }
    download_next(&records, fetched).await;

    assert!(records.queued_downloads_for_test().await.is_empty());
    let texts = texts_of(&records.store, FIRST).await;
    assert!(texts.iter().all(|text| text.bio.is_none() && text.links.is_empty()), "{texts:?}");
    assert!(picture_ids_of(&records.store, FIRST).await.is_empty());
    assert_eq!(other_names(&records, FIRST).await, Vec::<String>::new());
}

/// A person a source asked a key for leaves the queue, and a later credit
/// queues them again.
#[tokio::test]
async fn a_person_a_source_asked_a_key_for_is_queued_by_a_later_credit() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;

    download_next(&records, FetchedPerson { held_back: true, ..FetchedPerson::default() }).await;
    assert!(records.queued_downloads_for_test().await.is_empty());

    queue(&records, &[FIRST], &[], 2).await;
    assert_eq!(records.queued_downloads_for_test().await, [FIRST]);
}

/// The people credited on a release whose details are open come first, and a
/// person waiting to be asked about again is passed over.
#[tokio::test]
async fn the_people_of_an_open_release_come_first() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;
    queue(&records, &[SECOND], &[], 2).await;

    let first = |turn| Some((FIRST.to_string(), turn));
    let second = |turn| Some((SECOND.to_string(), turn));
    assert_eq!(next(&records, &[], &[]).await, first(Turn::Queue));
    assert_eq!(next(&records, &[], &[RELEASE]).await, second(Turn::Release));
    put_off(&records, &[], &[RELEASE]).await;
    assert_eq!(next(&records, &[], &[RELEASE]).await, first(Turn::Queue));
    put_off(&records, &[], &[]).await;
    assert_eq!(next(&records, &[], &[]).await, None);
}

/// A person whose page is open comes before the people of an open release, the
/// page named first before the others, and a page of a person who is not
/// queued changes nothing.
#[tokio::test]
async fn the_people_of_open_pages_come_before_those_of_an_open_release() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;
    queue(&records, &[SECOND], &[], 2).await;

    let first = Some((FIRST.to_string(), Turn::Page));
    assert_eq!(next(&records, &[FIRST], &[RELEASE]).await, first);
    assert_eq!(next(&records, &[SECOND, FIRST], &[]).await, Some((SECOND.to_string(), Turn::Page)));
    put_off(&records, &[SECOND], &[]).await;
    assert_eq!(next(&records, &[SECOND, FIRST], &[]).await, first);
    assert_eq!(next(&records, &[NO_RECORD], &[]).await, Some((FIRST.to_string(), Turn::Queue)));
}

/// Opening the page of a person waiting to be asked about again asks about them
/// now.
#[tokio::test]
async fn a_waiting_person_is_asked_about_now_once_their_page_opens() {
    let (records, _temp) = library().await;
    queue(&records, &[FIRST], &[], 1).await;
    put_off(&records, &[], &[]).await;
    assert_eq!(next(&records, &[FIRST], &[]).await, None);

    records.queue_opened_person(FIRST).await.unwrap();

    assert_eq!(next(&records, &[FIRST], &[]).await, Some((FIRST.to_string(), Turn::Page)));
}

/// Put off the person who comes next with `pages` and `open` open, as a failed
/// download does.
async fn put_off(records: &Records, pages: &[&str], open: &[&str]) {
    let ids = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    let next = records.next_download(&ids(pages), &ids(open)).await.unwrap();
    let (download, _) = next.expect("one is queued");
    records.requeue_download(&download, 1_000).await.unwrap();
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

    assert_eq!(next(&records, &[], &[]).await, Some((FIRST.to_string(), Turn::Queue)));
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

/// The other names `person` shows with.
async fn other_names(records: &Records, person: &str) -> Vec<String> {
    let statement =
        crate::records::person_names::OtherNamesOfPersonParams { artist: person.to_string() };
    let (names, _count) = records
        .store
        .read(move |sql| Ok(bae_store::statement_row(&sql, &statement)?.listed.into_names()))
        .await
        .unwrap();
    names.into_iter().map(|name| name.credit.name).collect()
}
