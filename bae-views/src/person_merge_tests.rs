//! A merge's finder over everyone bae knows.

use crate::artist_search::ArtistSearchRequest;
use crate::person_page::PersonSectionKind;
use crate::person_page_tests::{seeded, OTHER};
use crate::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_types::credit_role::{CreditRole, CreditRoleKind};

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
