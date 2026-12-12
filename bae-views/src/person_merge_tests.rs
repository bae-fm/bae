//! A merge's finder over everyone bae knows.

use crate::artist_search::ArtistSearchRequest;
use crate::person_page::PersonSectionKind;
use crate::*;
use bae_catalogs::catalog::Catalog;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};

const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";
const OTHER: &str = "0a1b2c3d-0001-4000-8000-000000000002";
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

const LONE: &str = "0a1b2c3d-0001-4000-8000-0000000000aa";

async fn seeded_with_lone_person() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = seeded().await;
    RecordsFixture::new().artist(LONE, "Lone Name").write(&test_records(&db)).await;
    (db, tmp)
}

fn finding(text: &str, excluding: &str) -> Option<ArtistSearchRequest> {
    LibrarySearchQuery::parse(text)
        .map(|query| ArtistSearchRequest { query, excluding: Some(excluding.to_string()) })
}

async fn candidates(
    db: &Store,
    text: &str,
    excluding: &str,
) -> Vec<(DbPerson, Vec<PersonSectionKind>)> {
    let read = LibraryViews::new(db.clone())
        .subscribe_artist_search_window(finding(text, excluding), ListWindow::top(10))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    read.rows
        .into_iter()
        .map(|(row, _key)| {
            let (found, sections) = row.into_result();
            (found.artist, sections)
        })
        .collect()
}

/// Everyone bae knows is found, a person with no album of their own too, and
/// each shows the sections their page has in page order, never a count.
#[tokio::test]
async fn each_found_person_shows_the_sections_their_page_has() {
    let (db, _tmp) = seeded_with_lone_person().await;

    let found = candidates(&db, "name", OTHER).await;

    let shown: Vec<_> =
        found.iter().map(|(artist, sections)| (artist.name.as_str(), sections)).collect();
    assert_eq!(
        shown,
        [
            ("Lone Name", &vec![]),
            (
                "Person Name",
                &vec![
                    PersonSectionKind::Albums,
                    PersonSectionKind::Works,
                    PersonSectionKind::Role(CreditRole::Performer(None)),
                    PersonSectionKind::Role(CreditRole::Kind(CreditRoleKind::Producer)),
                ]
            ),
        ]
    );
}
