//! The pictures kept for a person, and which source pictures they copy.

use super::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;

const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";

/// A library of one person.
async fn seeded() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new().artist(PERSON, "Person Name").write(&test_records(&db)).await;
    (db, tmp)
}

#[tokio::test]
async fn a_person_with_no_kept_picture_lists_none() {
    let (db, _tmp) = seeded().await;

    let kept = subscribe_person_pictures(&db, PERSON).next_inline().await.unwrap().unwrap();

    assert!(kept.pictures.is_empty());
    assert_eq!(kept.count, 0);
}

#[tokio::test]
async fn the_kept_pictures_list_in_order_with_the_main_one_marked() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    let first = records.keep_person_picture(PERSON, b"one".to_vec(), None).await.unwrap();
    let second = records
        .keep_person_picture(PERSON, b"two".to_vec(), Some("https://example.test/p.jpg".into()))
        .await
        .unwrap();

    let kept = subscribe_person_pictures(&db, PERSON).next_inline().await.unwrap().unwrap();

    assert_eq!(kept.count, 2);
    let shown: Vec<_> = kept
        .pictures
        .iter()
        .map(|picture| {
            (picture.picture_id.as_str(), picture.is_main, picture.origin_url.as_deref())
        })
        .collect();
    assert_eq!(
        shown,
        [
            (first.as_str(), true, None),
            (second.as_str(), false, Some("https://example.test/p.jpg"))
        ]
    );
    assert!(kept.pictures.iter().all(|picture| picture.image.is_some()));
    let one = subscribe_person_picture(&db, PERSON, &second)
        .next_inline()
        .await
        .unwrap()
        .unwrap()
        .expect("the person keeps the picture");
    assert_eq!((one.picture_id.as_str(), one.is_main), (second.as_str(), false));
    assert!(subscribe_person_picture(&db, PERSON, "no-such-picture")
        .next_inline()
        .await
        .unwrap()
        .unwrap()
        .is_none());
}

/// A kept picture copied from Discogs names the page of the Discogs record the
/// person links; one from Wikimedia Commons or from a file names none.
#[tokio::test]
async fn a_kept_picture_from_discogs_names_the_discogs_page() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(PERSON, "Person Name")
        .catalog_ids(PERSON, Some("510001"), None)
        .write(&test_records(&db))
        .await;
    let records = test_records(&db);
    let origins =
        [Some("https://i.discogs.com/p.jpg"), Some("https://upload.wikimedia.org/p.jpg"), None];
    let mut ids = Vec::new();
    for (bytes, origin) in [b"one", b"two", b"six"].into_iter().zip(origins) {
        let origin = origin.map(str::to_string);
        ids.push(records.keep_person_picture(PERSON, bytes.to_vec(), origin).await.unwrap());
    }

    let kept = subscribe_person_pictures(&db, PERSON).next_inline().await.unwrap().unwrap();
    let one = subscribe_person_picture(&db, PERSON, &ids[0])
        .next_inline()
        .await
        .unwrap()
        .unwrap()
        .expect("the person keeps the picture");

    let page = "https://www.discogs.com/artist/510001";
    let pages: Vec<_> = kept
        .pictures
        .iter()
        .map(|picture| picture.discogs_page.as_ref().map(url::Url::as_str))
        .collect();
    assert_eq!(pages, [Some(page), None, None]);
    assert_eq!(one.discogs_page.map(String::from).as_deref(), Some(page));
}

/// A source picture is kept once a kept picture copies its address.
#[tokio::test]
async fn a_source_picture_is_kept_once_a_picture_copies_its_address() {
    let (db, _tmp) = seeded().await;
    test_records(&db)
        .keep_person_picture(PERSON, b"one".to_vec(), Some("https://example.test/p.jpg".into()))
        .await
        .unwrap();
    let asked =
        vec!["https://example.test/q.jpg".to_string(), "https://example.test/p.jpg".to_string()];
    let mut query = subscribe_source_pictures_kept(&db, PERSON);
    query.requests().set(asked.clone()).unwrap();
    let mut event = query.next_inline().await.unwrap();
    while event.request != asked {
        event = query.next_inline().await.unwrap();
    }
    assert_eq!(
        event.result.unwrap(),
        [
            ("https://example.test/q.jpg".to_string(), false),
            ("https://example.test/p.jpg".to_string(), true)
        ]
    );
    let is_kept = |url: &'static str| {
        let db = db.clone();
        async move {
            subscribe_source_picture_kept(&db, PERSON, url).next_inline().await.unwrap().unwrap()
        }
    };
    assert!(is_kept("https://example.test/p.jpg").await);
    assert!(!is_kept("https://example.test/q.jpg").await);
}
