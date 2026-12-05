//! The Members and Member of sections of a person's page: the sections a
//! band and a member have, and each section's rows, count and keys.

use crate::person_members::{MembershipSide, PersonMember};
use crate::person_page::{PersonSection, PersonSectionKind};
use crate::person_page_tests::{seeded, OTHER, PERSON};
use crate::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::person_fill::{FilledMemberships, PersonFill};
use bae_catalogs::person_sources::CatalogMembership;
use bae_records::test_fixtures::test_records;

/// The Discogs artist `OTHER` links.
const OTHER_DISCOGS_ID: &str = "3";

/// A member Discogs names as its artist `id`.
fn member(id: &str, name: &str, instruments: &[&str]) -> CatalogMembership {
    CatalogMembership {
        catalog: LookupCatalog::Discogs,
        id: id.to_string(),
        name: name.to_string(),
        instruments: instruments.iter().map(|instrument| instrument.to_string()).collect(),
    }
}

/// Store `members` as the members of `PERSON`.
async fn store_members(db: &Store, members: Vec<CatalogMembership>) {
    let memberships = FilledMemberships { members: Some(members), bands: None };
    let fill = PersonFill { memberships: Some(memberships), ..PersonFill::default() };
    test_records(db).fill_person_for_test(PERSON, fill).await;
}

/// The person `PERSON` as a band of three members: `OTHER`, whom other
/// credits name, and two no other credit names.
async fn band() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = seeded().await;
    test_records(&db)
        .link_person_catalog_record_for_test(OTHER, LookupCatalog::Discogs, OTHER_DISCOGS_ID)
        .await
        .unwrap();
    store_members(
        &db,
        vec![
            member("1", "Zed Member", &["drums", "bass"]),
            member("2", "Amy Member", &[]),
            member(OTHER_DISCOGS_ID, "Other Name", &["voice"]),
        ],
    )
    .await;
    (db, tmp)
}

async fn sections(db: &Store, artist: &str) -> Vec<PersonSection> {
    LibraryViews::new(db.clone())
        .subscribe_person_sections(artist, 3)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

async fn rows(db: &Store, artist: &str, side: MembershipSide, limit: u64) -> Vec<PersonMember> {
    LibraryViews::new(db.clone())
        .subscribe_person_member_window(artist, side, ListWindow { from: None, limit })
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .rows
        .into_iter()
        .map(|(member, _key)| member)
        .collect()
}

/// The id of the member of `PERSON` named `name`.
async fn member_id(db: &Store, name: &str) -> String {
    rows(db, PERSON, MembershipSide::Members, 10)
        .await
        .into_iter()
        .find(|row| row.artist.name == name)
        .unwrap_or_else(|| panic!("a member named {name}"))
        .artist
        .id
}

fn names(rows: &[PersonMember]) -> Vec<&str> {
    rows.iter().map(|row| row.artist.name.as_str()).collect()
}

#[tokio::test]
async fn a_band_has_a_members_section_after_its_works() {
    let (db, _tmp) = band().await;
    let kinds: Vec<_> = sections(&db, PERSON)
        .await
        .into_iter()
        .map(|section| (section.kind, section.count))
        .collect();
    assert_eq!(
        kinds[..3],
        [
            (PersonSectionKind::Albums, 2),
            (PersonSectionKind::Works, 1),
            (PersonSectionKind::Members, 3)
        ]
    );
}

#[tokio::test]
async fn a_member_has_a_member_of_section_and_a_member_with_no_credit_has_only_it() {
    let (db, _tmp) = band().await;
    let other = member_id(&db, "Other Name").await;
    assert_eq!(other, OTHER, "the member Discogs names is the person who links it");
    let found = sections(&db, &other).await;
    assert!(found
        .iter()
        .any(|section| section.kind == PersonSectionKind::MemberOf && section.count == 1));
    let amy = rows(&db, PERSON, MembershipSide::Members, 5).await.remove(0);
    assert_eq!(amy.artist.name, "Amy Member");
    assert_eq!(
        sections(&db, &amy.artist.id).await,
        [PersonSection {
            kind: PersonSectionKind::MemberOf,
            count: 1,
            shown: 1,
            shows_see_all: false
        }]
    );
}

#[tokio::test]
async fn the_members_list_by_name_with_what_they_play() {
    let (db, _tmp) = band().await;
    let found = rows(&db, PERSON, MembershipSide::Members, 5).await;
    assert_eq!(names(&found), ["Amy Member", "Other Name", "Zed Member"]);
    assert_eq!(found[0].instruments, Vec::<String>::new());
    assert_eq!(found[1].instruments, ["voice"]);
    assert_eq!(found[2].instruments, ["bass", "drums"]);
    assert!(found.iter().all(|row| row.picture.is_none()));
}

#[tokio::test]
async fn a_member_lists_its_bands() {
    let (db, _tmp) = band().await;
    let other = member_id(&db, "Other Name").await;
    let found = rows(&db, &other, MembershipSide::MemberOf, 5).await;
    assert_eq!(names(&found), ["Person Name"]);
    assert_eq!(found[0].instruments, ["voice"]);
    assert_eq!(rows(&db, &other, MembershipSide::Members, 5).await, []);
}

#[tokio::test]
async fn a_window_from_a_key_the_count_and_the_position_of_a_key_agree() {
    let (db, _tmp) = band().await;
    let views = LibraryViews::new(db.clone());
    assert_eq!(
        names(&rows(&db, PERSON, MembershipSide::Members, 2).await),
        ["Amy Member", "Other Name"]
    );
    let key = views
        .person_member_key_at(PERSON, MembershipSide::Members, 1)
        .await
        .unwrap()
        .expect("a key");
    let from = views
        .subscribe_person_member_window(
            PERSON,
            MembershipSide::Members,
            ListWindow { from: Some(key.clone()), limit: 5 },
        )
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    let from: Vec<_> = from.rows.into_iter().map(|(row, _)| row.artist.name).collect();
    assert_eq!(from, ["Other Name", "Zed Member"]);
    let before = views
        .subscribe_person_member_position(PERSON, MembershipSide::Members, key)
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    assert_eq!(before, 1);
    let count = views
        .subscribe_person_member_count(PERSON, MembershipSide::Members)
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(count, 3);
    let other = member_id(&db, "Other Name").await;
    assert!(views
        .person_member_key_at(&other, MembershipSide::Members, 0)
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn a_members_section_shows_five_rows_and_offers_see_all_past_them() {
    let (db, _tmp) = seeded().await;
    let many: Vec<_> = (0..7)
        .map(|number| member(&format!("{}", 100 + number), &format!("Member {number}"), &[]))
        .collect();
    store_members(&db, many).await;
    let section = sections(&db, PERSON)
        .await
        .into_iter()
        .find(|section| section.kind == PersonSectionKind::Members)
        .expect("a Members section");
    assert_eq!((section.count, section.shown, section.shows_see_all), (7, 5, true));
}
