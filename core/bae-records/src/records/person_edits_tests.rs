//! A person's changes to an artist: its name, and a merge with another artist.

use super::*;
use crate::credits::OtherName;
use crate::test_fixtures::library::RecordsFixture;

/// The smaller of the two artists' ids, so the merge keeps it.
const FIRST: &str = "1a000000-0000-4000-8000-000000000001";
const SECOND: &str = "2b000000-0000-4000-8000-000000000002";
const FIRST_ALBUM: &str = "3c000000-0000-4000-8000-000000000003";
const SECOND_ALBUM: &str = "4d000000-0000-4000-8000-000000000004";

fn entered(name: &str) -> bae_store::EnteredName {
    bae_store::EnteredName::parse(name).unwrap()
}

/// A library of two artists, `FIRST` sorted as "Name, First", each credited
/// on an album of its own, `SECOND`'s credit printing "Printed Second".
async fn two_people() -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new()
        .sorted_person(FIRST, "First Name", "Name, First")
        .artist(SECOND, "Second Name")
        .catalog_ids(SECOND, Some("discogs-2"), None)
        .album(FIRST_ALBUM, "First Album", None, &[FIRST])
        .album(SECOND_ALBUM, "Second Album", None, &[SECOND])
        .edit(|rows| rows.album_people[1].credit = Some(OtherName::of("Printed Second")))
        .write(&records)
        .await;
    (records, temp)
}

/// Rename the artist through the person edit, with no source for the name.
async fn rename(records: &Records, id: &str, name: &str) {
    let edit = crate::PersonEdit {
        name: Some(crate::NameEdit { name: entered(name), source: None }),
        ..crate::PersonEdit::default()
    };
    records.edit_person(id, edit).await.unwrap();
}

async fn artist(records: &Records, id: &str) -> DbPerson {
    records.find_person_by_id(id).await.unwrap().unwrap()
}

/// The album's one credit: the artist it shows and the name it prints.
async fn credit(records: &Records, album: &str) -> (String, String) {
    let credits = records.get_people_for_album(album).await.unwrap();
    let [credit] = credits.as_slice() else { panic!("one credit, got {credits:?}") };
    (credit.artist.id.clone(), credit.printed().to_string())
}

/// A new name is the artist's own from then on: its credits print it, and
/// the sort name made for the old name goes. A new spelling of the same
/// folded name keeps the sort name.
#[tokio::test]
async fn a_new_name_prints_on_its_credits_and_drops_the_old_names_sort_name() {
    let (records, _temp) = two_people().await;

    rename(&records, FIRST, "FIRST NAME").await;
    let respelled = artist(&records, FIRST).await;
    assert_eq!(
        (respelled.name.as_str(), respelled.sort_name.as_deref()),
        ("FIRST NAME", Some("Name, First"))
    );

    rename(&records, FIRST, "Renamed").await;
    let renamed = artist(&records, FIRST).await;
    assert_eq!((renamed.name.as_str(), renamed.sort_name), ("Renamed", None));
    assert_eq!(credit(&records, FIRST_ALBUM).await, (FIRST.to_string(), "Renamed".to_string()));
}

/// Renaming an artist to one of its other names leaves that name no
/// other name: the credits that printed it link none and print the artist's
/// own name.
#[tokio::test]
async fn a_new_name_that_is_a_printed_name_takes_that_names_credits() {
    let (records, _temp) = two_people().await;

    rename(&records, SECOND, "printed second").await;

    let credits = records.get_people_for_album(SECOND_ALBUM).await.unwrap();
    assert_eq!(credits[0].credit, None);
    assert_eq!(credits[0].printed(), "printed second");
    let names = records
        .store
        .read_row(crate::records::person_names::OtherNameCountParams {})
        .await
        .unwrap()
        .names;
    assert_eq!(names, 0);
}

/// A merge keeps the artist with the smaller id, whichever artist the person
/// merged from, and the survivor goes by the name they kept with that
/// artist's sort name. It takes the other's catalog ids, and every credit of
/// both shows it, a printed name still printing.
#[tokio::test]
async fn a_merge_keeps_the_smaller_id_under_the_kept_name() {
    let (records, _temp) = two_people().await;

    records.merge_people(SECOND, FIRST, KeptName::This).await.unwrap();

    let merged = artist(&records, FIRST).await;
    assert_eq!(
        (merged.name.as_str(), merged.sort_name, merged.discogs_artist_id.as_deref()),
        ("Second Name", None, Some("discogs-2"))
    );
    assert_eq!(credit(&records, FIRST_ALBUM).await, (FIRST.to_string(), "Second Name".to_string()));
    assert_eq!(
        credit(&records, SECOND_ALBUM).await,
        (FIRST.to_string(), "Printed Second".to_string())
    );
}

/// The artists' printed other names the first artist shows with.
async fn other_names(records: &Records, artist: &str) -> Vec<String> {
    let artist = artist.to_string();
    let (names, _) = records
        .store
        .read(move |sql| {
            let statement = crate::records::person_names::OtherNamesOfPersonParams { artist };
            Ok(bae_store::statement_row(&sql, &statement)?.listed.into_names())
        })
        .await
        .unwrap();
    names.into_iter().map(|name| name.credit.name).collect()
}

/// A merge keeps the dropped artist's own name as one of the survivor's other
/// names, and its credits that linked no name keep printing it.
#[tokio::test]
async fn a_merge_keeps_the_dropped_artists_name_as_an_other_name() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new()
        .artist(FIRST, "First Name")
        .artist(SECOND, "Second Name")
        .album(SECOND_ALBUM, "Second Album", None, &[SECOND])
        .write(&records)
        .await;

    records.merge_people(FIRST, SECOND, KeptName::This).await.unwrap();

    assert_eq!(
        credit(&records, SECOND_ALBUM).await,
        (FIRST.to_string(), "Second Name".to_string())
    );
    assert_eq!(other_names(&records, FIRST).await, ["Second Name"]);
}

/// The credits of an artist merged into the dropped one earlier, whose name
/// folds to the dropped one's, keep printing it.
#[tokio::test]
async fn a_merge_keeps_the_name_of_an_artist_merged_into_the_dropped_one_earlier() {
    const THIRD: &str = "5e000000-0000-4000-8000-000000000005";
    const THIRD_ALBUM: &str = "6f000000-0000-4000-8000-000000000006";
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new()
        .artist(FIRST, "First Name")
        .artist(SECOND, "Second Name")
        .artist(THIRD, "SECOND NAME")
        .album(THIRD_ALBUM, "Third Album", None, &[THIRD])
        .write(&records)
        .await;
    records.merge_people(SECOND, THIRD, KeptName::This).await.unwrap();

    records.merge_people(FIRST, SECOND, KeptName::This).await.unwrap();

    assert_eq!(credit(&records, THIRD_ALBUM).await, (FIRST.to_string(), "Second Name".to_string()));
}

/// A merge that keeps the dropped artist's name as the survivor's own adds no
/// other name.
#[tokio::test]
async fn a_merge_under_the_dropped_artists_name_adds_no_other_name() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new()
        .artist(FIRST, "First Name")
        .artist(SECOND, "Second Name")
        .album(SECOND_ALBUM, "Second Album", None, &[SECOND])
        .write(&records)
        .await;

    records.merge_people(SECOND, FIRST, KeptName::This).await.unwrap();

    assert_eq!(
        credit(&records, SECOND_ALBUM).await,
        (FIRST.to_string(), "Second Name".to_string())
    );
    assert!(other_names(&records, FIRST).await.is_empty());
}

/// Keeping the survivor's own name keeps its sort name too.
#[tokio::test]
async fn keeping_the_survivors_name_keeps_its_sort_name() {
    let (records, _temp) = two_people().await;

    records.merge_people(SECOND, FIRST, KeptName::Other).await.unwrap();

    let merged = artist(&records, FIRST).await;
    assert_eq!(
        (merged.name.as_str(), merged.sort_name.as_deref()),
        ("First Name", Some("Name, First"))
    );
}

/// A merge naming one artist twice, or an artist already merged away, is
/// refused, and an edit of an artist merged away is too; nothing is written.
#[tokio::test]
async fn a_merge_or_edit_of_an_artist_not_its_own_is_refused() {
    let (records, _temp) = two_people().await;

    let same = records.merge_people(FIRST, FIRST, KeptName::This).await;
    assert!(
        matches!(&same, Err(WriteError::Refused(PersonEditRefusal::SamePerson(id))) if id == FIRST),
        "{same:?}"
    );

    records.merge_people(FIRST, SECOND, KeptName::This).await.unwrap();
    let again = records.merge_people(SECOND, FIRST, KeptName::This).await;
    assert!(
        matches!(&again, Err(WriteError::Refused(PersonEditRefusal::PersonMissing(id))) if id == SECOND),
        "{again:?}"
    );
    let edit = crate::PersonEdit {
        name: Some(crate::NameEdit { name: entered("Renamed"), source: None }),
        ..crate::PersonEdit::default()
    };
    let edit = records.edit_person(SECOND, edit).await;
    assert!(
        matches!(&edit, Err(WriteError::Refused(PersonEditRefusal::PersonMissing(id))) if id == SECOND),
        "{edit:?}"
    );
    assert_eq!(artist(&records, SECOND).await.name, "Second Name");
}

/// A save that leaves the name as it is leaves the source the name was
/// picked from, and a new name has none.
#[tokio::test]
async fn a_save_that_keeps_the_name_keeps_its_source() {
    let (records, _temp) = two_people().await;
    let named = crate::PersonEdit {
        name: Some(crate::NameEdit {
            name: entered("Picked Name"),
            source: Some(crate::PersonSource::Discogs),
        }),
        ..crate::PersonEdit::default()
    };
    records.edit_person(FIRST, named).await.unwrap();

    rename(&records, FIRST, "Picked Name").await;
    let kept = records.find_person_by_id(FIRST).await.unwrap().unwrap();
    assert_eq!(kept.name, "Picked Name");
    let rows = records
        .store
        .read_rows(crate::records::person_edit::NameSourceOfArtistParams {
            artist: FIRST.to_string(),
        })
        .await
        .unwrap();
    assert_eq!(rows[0].name_source.as_deref(), Some("discogs"));

    rename(&records, FIRST, "Another Name").await;
    let rows = records
        .store
        .read_rows(crate::records::person_edit::NameSourceOfArtistParams {
            artist: FIRST.to_string(),
        })
        .await
        .unwrap();
    assert_eq!(rows[0].name_source, None);
}

/// A merge that gives the survivor a record queues the survivor.
#[tokio::test]
async fn a_merge_that_gives_the_survivor_a_record_queues_them() {
    let (records, _temp) = two_people().await;
    assert!(records.queued_downloads_for_test().await.is_empty());

    records.merge_people(FIRST, SECOND, KeptName::This).await.unwrap();

    assert_eq!(records.queued_downloads_for_test().await, [FIRST]);
}
