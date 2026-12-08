//! A person's link to a catalog record: at most one in each catalog, filled
//! in where there is none, and one id is one artist.

use super::super::person_fill::PeopleFills;
use super::*;
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::catalog::LookupCatalog;

const FIRST: &str = "1a000000-0000-4000-8000-000000000001";
const SECOND: &str = "2b000000-0000-4000-8000-000000000002";
const ABSENT: &str = "9f000000-0000-4000-8000-000000000009";

async fn library(fixture: RecordsFixture) -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    fixture.write(&records).await;
    (records, temp)
}

async fn ids(records: &Records, artist: &str) -> (Option<String>, Option<String>) {
    let artist = records.find_person_by_id(artist).await.unwrap().unwrap();
    (artist.discogs_artist_id, artist.musicbrainz_artist_id)
}

/// A catalog the artist has no record in takes the linked one, and the other
/// catalog stays as it was.
#[tokio::test]
async fn a_catalog_with_no_record_takes_the_linked_one() {
    let (records, _temp) =
        library(RecordsFixture::new().artist(FIRST, "First").catalog_ids(FIRST, Some("d1"), None))
            .await;

    records
        .link_person_catalog_record_for_test(FIRST, LookupCatalog::MusicBrainz, "mb-1")
        .await
        .unwrap();

    assert_eq!(ids(&records, FIRST).await, (Some("d1".into()), Some("mb-1".into())));
}

/// Linking the record the artist already links changes nothing.
#[tokio::test]
async fn linking_the_same_record_again_is_no_change() {
    let (records, _temp) = library(RecordsFixture::new().artist(FIRST, "First").catalog_ids(
        FIRST,
        None,
        Some("mb-1"),
    ))
    .await;

    records
        .link_person_catalog_record_for_test(FIRST, LookupCatalog::MusicBrainz, "mb-1")
        .await
        .unwrap();

    assert_eq!(ids(&records, FIRST).await, (None, Some("mb-1".into())));
}

/// A person links at most one record in a catalog: a different record is
/// refused, and nothing is written. A blank id and a missing artist are
/// refused too.
#[tokio::test]
async fn a_second_record_in_a_catalog_a_blank_id_and_a_missing_artist_are_refused() {
    let (records, _temp) = library(RecordsFixture::new().artist(FIRST, "First").catalog_ids(
        FIRST,
        None,
        Some("mb-1"),
    ))
    .await;

    let second = records
        .link_person_catalog_record_for_test(FIRST, LookupCatalog::MusicBrainz, "mb-2")
        .await;
    assert!(matches!(
        second,
        Err(WriteError::Refused(PersonEditRefusal::CatalogRecordTaken { .. }))
    ));
    let blank =
        records.link_person_catalog_record_for_test(FIRST, LookupCatalog::Discogs, "  ").await;
    assert!(matches!(blank, Err(WriteError::Refused(PersonEditRefusal::BlankCatalogRecord))));
    let missing =
        records.link_person_catalog_record_for_test(ABSENT, LookupCatalog::Discogs, "d1").await;
    assert!(matches!(missing, Err(WriteError::Refused(PersonEditRefusal::PersonMissing(_)))));
    assert_eq!(ids(&records, FIRST).await, (None, Some("mb-1".into())));
}

/// One id is one artist: linking a record another artist holds merges the
/// two into the one with the smaller id, which takes the ids it lacks.
#[tokio::test]
async fn linking_a_record_another_artist_holds_merges_them() {
    let (records, _temp) =
        library(RecordsFixture::new().artist(FIRST, "First").artist(SECOND, "Second").catalog_ids(
            SECOND,
            Some("d2"),
            Some("mb-2"),
        ))
        .await;

    records
        .link_person_catalog_record_for_test(SECOND, LookupCatalog::Discogs, "d2")
        .await
        .unwrap();
    records
        .link_person_catalog_record_for_test(FIRST, LookupCatalog::MusicBrainz, "mb-2")
        .await
        .unwrap();

    assert_eq!(ids(&records, FIRST).await, (Some("d2".into()), Some("mb-2".into())));
    let shown = records.find_person_by_id(SECOND).await.unwrap();
    assert!(shown.is_some(), "the absorbed artist's row stays");
}

/// An artist's linked records list in catalog order, each with the address
/// of its catalog page.
#[tokio::test]
async fn the_linked_records_name_their_catalog_pages() {
    let (records, _temp) = library(RecordsFixture::new().artist(FIRST, "First").catalog_ids(
        FIRST,
        Some("12"),
        Some("abc"),
    ))
    .await;
    let artist = records.find_person_by_id(FIRST).await.unwrap().unwrap();

    let linked = linked_records(&artist);

    assert_eq!(
        linked,
        [
            LinkedRecord {
                catalog: LookupCatalog::MusicBrainz,
                record_id: "abc".into(),
                url: "https://musicbrainz.org/artist/abc".into()
            },
            LinkedRecord {
                catalog: LookupCatalog::Discogs,
                record_id: "12".into(),
                url: "https://www.discogs.com/artist/12".into()
            },
        ]
    );
    let none = RecordsFixture::new().artist(SECOND, "Second");
    let (records, _temp) = library(none).await;
    let artist = records.find_person_by_id(SECOND).await.unwrap().unwrap();
    assert!(linked_records(&artist).is_empty());
}

/// The artist that survives a link's merge keeps its own name and sort name:
/// a sort name sorts the name it was made for.
#[tokio::test]
async fn the_survivor_of_a_linked_merge_keeps_its_own_sort_name() {
    let (records, _temp) = library(
        RecordsFixture::new()
            .artist(FIRST, "First")
            .sorted_person(SECOND, "Second", "Second, Sorted")
            .catalog_ids(SECOND, Some("d2"), None),
    )
    .await;

    records.link_person_catalog_record_for_test(FIRST, LookupCatalog::Discogs, "d2").await.unwrap();

    let survivor = records.find_person_by_id(FIRST).await.unwrap().unwrap();
    assert_eq!((survivor.name.as_str(), survivor.sort_name), ("First", None));
}

/// An artist that takes a record stores what was fetched for them as
/// linking it.
#[tokio::test]
async fn an_artist_that_takes_a_record_stores_what_was_fetched_for_it() {
    let (records, _temp) = library(RecordsFixture::new().artist(FIRST, "First")).await;
    let target = records
        .linked_person_to_fill(FIRST, LookupCatalog::Discogs, "d1")
        .await
        .unwrap()
        .expect("the link gives the artist a record");
    let fetched = bae_catalogs::person_fill::FetchedPerson {
        records: target.records,
        fill: bae_catalogs::person_fill::PersonFill {
            texts: vec![bae_catalogs::person_fill::FilledText {
                language: "en".to_string(),
                bio: Some(bae_catalogs::person_fill::FilledBio {
                    text: "Discogs says so.".to_string(),
                    source: bae_catalogs::person_fill::BioSource::Discogs,
                }),
                links: vec!["https://example.test/first".to_string()],
            }],
            ..Default::default()
        },
        picture: None,
    };
    let fill = PeopleFillsWrite::new(
        PeopleFills { people: vec![fetched], members: Vec::new() },
        &coven::UuidIds,
        time::UtcDateTime::now(),
    );

    records
        .link_person_catalog_record(FIRST, LookupCatalog::Discogs, "d1", Some(fill))
        .await
        .unwrap();

    let texts = crate::test_fixtures::person_fills::texts_of(&records.store, FIRST).await;
    let stored: Vec<_> = texts
        .iter()
        .map(|text| (text.language.as_str(), text.bio.as_deref(), text.links.clone()))
        .collect();
    assert_eq!(
        stored,
        [("en", Some("Discogs says so."), vec!["https://example.test/first".to_string()])]
    );
}

/// A link that gives the artist a record nothing was fetched for is refused,
/// and the artist keeps no record.
#[tokio::test]
async fn a_link_with_nothing_fetched_for_the_record_is_refused() {
    let (records, _temp) = library(RecordsFixture::new().artist(FIRST, "First")).await;

    let refused =
        records.link_person_catalog_record(FIRST, LookupCatalog::Discogs, "d1", None).await;

    assert!(
        matches!(refused, Err(WriteError::Refused(PersonEditRefusal::PeopleChanged))),
        "{refused:?}"
    );
    assert_eq!(ids(&records, FIRST).await, (None, None));
}

/// Linking a record whose fill names an alias that an artist merged into the
/// person already holds adds no second row: the survivor lists the name once.
#[tokio::test]
async fn a_linked_records_alias_that_a_merged_artist_holds_is_listed_once() {
    let (records, _temp) =
        library(RecordsFixture::new().artist(FIRST, "First").artist(SECOND, "Second").catalog_ids(
            SECOND,
            None,
            Some("mb-2"),
        ))
        .await;
    records
        .edit_person(
            SECOND,
            crate::PersonEdit {
                added_names: vec![bae_store::EnteredName::parse("Shared Alias").unwrap()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let target = records
        .linked_person_to_fill(FIRST, LookupCatalog::MusicBrainz, "mb-2")
        .await
        .unwrap()
        .expect("the link gives the artist a record");
    let fetched = bae_catalogs::person_fill::FetchedPerson {
        records: target.records,
        fill: bae_catalogs::person_fill::PersonFill {
            other_names: vec!["shared alias".to_string()],
            ..Default::default()
        },
        picture: None,
    };
    let fill = PeopleFillsWrite::new(
        PeopleFills { people: vec![fetched], members: Vec::new() },
        &coven::UuidIds,
        time::UtcDateTime::now(),
    );

    records
        .link_person_catalog_record(FIRST, LookupCatalog::MusicBrainz, "mb-2", Some(fill))
        .await
        .unwrap();

    let statement =
        crate::records::person_names::OtherNamesOfPersonParams { artist: FIRST.to_string() };
    let (names, _count) = records
        .store
        .read(move |sql| Ok(bae_store::statement_row(&sql, &statement)?.listed.into_names()))
        .await
        .unwrap();
    let listed: Vec<_> = names.iter().map(|name| name.credit.name.as_str()).collect();
    assert_eq!(listed, ["Second", "Shared Alias"]);
}
