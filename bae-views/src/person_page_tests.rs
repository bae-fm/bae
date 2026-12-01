//! A person's page's reads: the header, the sections the page has with their
//! counts, and each section's window of rows.

use crate::album_detail::ComposerDetailItem;
use crate::person_page::{PersonRole, PersonSection, PersonSectionKind};
use crate::*;
use bae_catalogs::catalog::Catalog;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};

const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";
const OTHER: &str = "0a1b2c3d-0001-4000-8000-000000000002";
const NOBODY: &str = "0a1b2c3d-0001-4000-8000-0000000000ff";
const ALBUM_OLD: &str = "0a1b2c3d-0002-4000-8000-000000000001";
const ALBUM_NEW: &str = "0a1b2c3d-0002-4000-8000-000000000002";
const ALBUM_GUEST: &str = "0a1b2c3d-0002-4000-8000-000000000003";
const ALBUM_OTHERS: &str = "0a1b2c3d-0002-4000-8000-000000000004";
const RELEASE_OLD: &str = "0a1b2c3d-0003-4000-8000-000000000001";
const RELEASE_NEW: &str = "0a1b2c3d-0003-4000-8000-000000000002";
const RELEASE_GUEST: &str = "0a1b2c3d-0003-4000-8000-000000000003";
const RELEASE_OTHERS: &str = "0a1b2c3d-0003-4000-8000-000000000004";
const TRACK_GUEST: &str = "0a1b2c3d-0004-4000-8000-000000000001";
const TRACK_NEW: &str = "0a1b2c3d-0004-4000-8000-000000000002";
const WORK: &str = "0a1b2c3d-0005-4000-8000-000000000001";
const PART: &str = "0a1b2c3d-0005-4000-8000-000000000002";

/// A person with two albums of their own, produced a third (a release credit)
/// and played piano on a track of the third and of their own newer album, plus
/// a writing credit on a work with a part, and one more album by somebody else.
async fn seeded() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    let producer = (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Producer));
    let piano = (
        Catalog::MusicBrainz,
        CreditedAs { role: CreditRole::Performer(None), qualifiers: Vec::new() },
    );
    RecordsFixture::new()
        .artist(PERSON, "Person Name")
        .artist(OTHER, "Other Name")
        .album(ALBUM_OLD, "Album Old", Some(1999), &[PERSON])
        .album(ALBUM_NEW, "Album New", Some(2005), &[PERSON])
        .album(ALBUM_GUEST, "Album Guest", Some(2001), &[OTHER])
        .album(ALBUM_OTHERS, "Album Others", Some(2002), &[OTHER])
        .release(ALBUM_OLD, RELEASE_OLD)
        .release(ALBUM_NEW, RELEASE_NEW)
        .release(ALBUM_GUEST, RELEASE_GUEST)
        .release(ALBUM_OTHERS, RELEASE_OTHERS)
        .tracks(RELEASE_GUEST, &[(TRACK_GUEST, "Track Guest")])
        .tracks(RELEASE_NEW, &[(TRACK_NEW, "Track New")])
        .release_role("0a1b2c3d-0006-4000-8000-000000000001", RELEASE_GUEST, PERSON, producer)
        .track_role("0a1b2c3d-0006-4000-8000-000000000002", TRACK_GUEST, PERSON, piano.clone())
        .track_role("0a1b2c3d-0006-4000-8000-000000000003", TRACK_NEW, PERSON, piano)
        .work(WORK, "Work Title")
        .work_of_type(PART, "Part Title", "part")
        .part(WORK, PART)
        .composer(PART, PERSON)
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

async fn sections(db: &Store, artist: &str) -> Vec<PersonSection> {
    LibraryViews::new(db.clone())
        .subscribe_person_sections(artist)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

#[tokio::test]
async fn a_page_lists_its_sections_with_their_counts_in_order() {
    let (db, _tmp) = seeded().await;
    let found = sections(&db, PERSON).await;
    let role = |kind: PersonSectionKind, count: u64| PersonSection { kind, count };
    assert_eq!(
        found,
        vec![
            role(PersonSectionKind::Albums, 2),
            role(PersonSectionKind::Works, 2),
            role(
                PersonSectionKind::Role(PersonRole { role: "performer".into(), role_words: None }),
                2
            ),
            role(
                PersonSectionKind::Role(PersonRole { role: "producer".into(), role_words: None }),
                1
            ),
        ]
    );
}

#[tokio::test]
async fn a_person_with_no_credits_has_no_section_and_an_unknown_one_has_no_head() {
    let (db, _tmp) = seeded().await;
    assert_eq!(sections(&db, NOBODY).await, vec![]);
    let views = LibraryViews::new(db.clone());
    let head = views
        .subscribe_person_head(Some(NOBODY.into()))
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    assert!(head.is_none());
}

#[tokio::test]
async fn the_head_names_the_person_even_when_no_album_lists_them() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let mut live = views.subscribe_person_head(Some(PERSON.into()));
    let head = live.next_inline().await.unwrap().result.unwrap().expect("a head");
    assert_eq!(head.artist.name, "Person Name");
    assert!(head.other_names.is_empty());
}

#[tokio::test]
async fn the_albums_window_runs_by_year_and_cuts_at_its_limit() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let rows = views
        .subscribe_person_albums(PERSON, ListPage { offset: 0, limit: 1 })
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    let ListRows::Albums(albums) = rows else { panic!("album rows") };
    assert_eq!(albums.len(), 1);
    assert_eq!(albums[0].album.id, ALBUM_OLD);
    let rows = views
        .subscribe_person_albums(PERSON, ListPage { offset: 1, limit: 5 })
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    let ListRows::Albums(albums) = rows else { panic!("album rows") };
    assert_eq!(albums.iter().map(|album| album.album.id.as_str()).collect::<Vec<_>>(), [ALBUM_NEW]);
}

#[tokio::test]
async fn a_role_section_lists_each_album_once_whichever_credit_holds_the_role() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let piano = PersonRole { role: "performer".into(), role_words: None };
    let rows = views
        .subscribe_person_role_albums(PERSON, piano, ListPage { offset: 0, limit: 5 })
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    let ListRows::Albums(albums) = rows else { panic!("album rows") };
    assert_eq!(
        albums.iter().map(|album| album.album.id.as_str()).collect::<Vec<_>>(),
        [ALBUM_GUEST, ALBUM_NEW]
    );
}

#[tokio::test]
async fn the_works_window_lists_each_work_with_its_parts_beneath() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let rows = views
        .subscribe_person_works(PERSON, ListPage { offset: 0, limit: 5 })
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    let ListRows::ComposerPage(rows) = rows else { panic!("work rows") };
    let works: Vec<_> = rows
        .iter()
        .map(|row| match &row.item {
            ComposerDetailItem::Work { work, part } => (work.work.id.clone(), *part),
            _ => panic!("only works"),
        })
        .collect();
    assert_eq!(works, [(WORK.to_string(), false), (PART.to_string(), true)]);
}
