//! A person's link to a catalog record: at most one in each catalog, filled
//! in where there is none, and one id is one artist.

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

    records.link_person_catalog_record(FIRST, LookupCatalog::MusicBrainz, "mb-1").await.unwrap();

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

    records.link_person_catalog_record(FIRST, LookupCatalog::MusicBrainz, "mb-1").await.unwrap();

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

    let second =
        records.link_person_catalog_record(FIRST, LookupCatalog::MusicBrainz, "mb-2").await;
    assert!(matches!(
        second,
        Err(WriteError::Refused(PersonEditRefusal::CatalogRecordTaken { .. }))
    ));
    let blank = records.link_person_catalog_record(FIRST, LookupCatalog::Discogs, "  ").await;
    assert!(matches!(blank, Err(WriteError::Refused(PersonEditRefusal::BlankCatalogRecord))));
    let missing = records.link_person_catalog_record(ABSENT, LookupCatalog::Discogs, "d1").await;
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

    records.link_person_catalog_record(SECOND, LookupCatalog::Discogs, "d2").await.unwrap();
    records.link_person_catalog_record(FIRST, LookupCatalog::MusicBrainz, "mb-2").await.unwrap();

    assert_eq!(ids(&records, FIRST).await, (Some("d2".into()), Some("mb-2".into())));
    let shown = records.find_person_by_id(SECOND).await.unwrap();
    assert!(shown.is_some(), "the absorbed artist's row stays");
}

/// An artist's linked records list in catalog order, each with the address
/// of its catalog page.
#[test]
fn the_linked_records_name_their_catalog_pages() {
    assert_eq!(
        linked_records(Some("abc"), Some("12")),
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
    assert!(linked_records(None, None).is_empty());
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

    records.link_person_catalog_record(FIRST, LookupCatalog::Discogs, "d2").await.unwrap();

    let survivor = records.find_person_by_id(FIRST).await.unwrap().unwrap();
    assert_eq!((survivor.name.as_str(), survivor.sort_name), ("First", None));
}

/// An artist that takes a record is queued for the download of its data, and
/// linking the record it already links queues nobody.
#[tokio::test]
async fn an_artist_that_takes_a_record_is_queued() {
    let (records, _temp) =
        library(RecordsFixture::new().artist(FIRST, "First").artist(SECOND, "Second").catalog_ids(
            SECOND,
            Some("d2"),
            None,
        ))
        .await;

    records.link_person_catalog_record(SECOND, LookupCatalog::Discogs, "d2").await.unwrap();
    assert!(records.queued_downloads_for_test().await.is_empty());

    records.link_person_catalog_record(FIRST, LookupCatalog::Discogs, "d1").await.unwrap();
    assert_eq!(records.queued_downloads_for_test().await, [FIRST]);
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
    records.link_person_catalog_record(FIRST, LookupCatalog::MusicBrainz, "mb-2").await.unwrap();

    records
        .fill_person_for_test(
            FIRST,
            bae_catalogs::person_fill::PersonFill {
                other_names: vec!["shared alias".to_string()],
                ..Default::default()
            },
        )
        .await;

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
