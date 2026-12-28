//! The Members and Member of sections of a person's page: each section's
//! rows, count and keys.

use super::*;
use crate::reads::person_page::tests::{seeded, OTHER, PERSON};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::person_fill::{FilledMemberships, PersonFill};
use bae_catalogs::person_sources::CatalogMembership;
use bae_records::test_fixtures::test_records;
use bae_store::Store;
use bae_util::test_channels::HANG_GUARD;

/// The Discogs artist `PERSON` links, whose members Discogs names.
const PERSON_DISCOGS_ID: &str = "9";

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

/// The library [`seeded`] makes, with `PERSON` linking a Discogs record, as a
/// person Discogs names members of does.
async fn seeded_band() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = seeded().await;
    test_records(&db)
        .link_person_catalog_record(PERSON, LookupCatalog::Discogs, PERSON_DISCOGS_ID)
        .await
        .unwrap();
    (db, tmp)
}

/// Store `members` as the members of `PERSON`.
async fn store_members(db: &Store, members: Vec<CatalogMembership>) {
    let memberships = FilledMemberships { members: Some(members), bands: None };
    let fill = PersonFill { memberships, ..PersonFill::default() };
    test_records(db).fill_person_for_test(PERSON, fill).await;
}

/// The person `PERSON` as a band of three members: `OTHER`, whom other
/// credits name, and two no other credit names.
async fn band() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = seeded_band().await;
    test_records(&db)
        .link_person_catalog_record(OTHER, LookupCatalog::Discogs, OTHER_DISCOGS_ID)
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

async fn rows(
    db: &Store,
    artist: &str,
    section: BridgeMembershipSection,
    limit: u64,
) -> Vec<BridgePersonMember> {
    subscribe_person_member_window(db, artist, section, ListWindow { from: None, limit })
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .read
        .rows
        .into_iter()
        .map(|(member, _key)| member)
        .collect()
}

/// The names of a window's people, and how many people its section has.
fn names_and_count(window: PersonMemberSectionWindow) -> (Vec<String>, u64) {
    let names = window.read.rows.into_iter().map(|(member, _key)| member.name).collect();
    (names, window.count)
}

/// Where the Discogs notice of the *Members* section of `PERSON` leads: on
/// the person's page, and over the section's whole list.
async fn notice_pages(db: &Store) -> (Option<String>, Option<String>) {
    let window = subscribe_person_member_window(
        db,
        PERSON,
        BridgeMembershipSection::Members,
        ListWindow { from: None, limit: 10 },
    )
    .next_inline()
    .await
    .expect("the query stays open")
    .result
    .unwrap();
    let address = |page: Option<url::Url>| page.map(String::from);
    let pages = window.discogs_pages;
    (address(pages.person_page), address(pages.see_all))
}

#[tokio::test]
async fn a_section_names_the_bands_discogs_page_while_it_shows_a_membership_discogs_named() {
    let (db, _tmp) = seeded_band().await;
    let page = Some(format!("https://www.discogs.com/artist/{PERSON_DISCOGS_ID}"));
    let from_musicbrainz = |name: &str| CatalogMembership {
        catalog: LookupCatalog::MusicBrainz,
        ..member(&format!("mb-{name}"), name, &[])
    };
    // Five names before the Discogs member's, so the page's section, which
    // shows five rows, leaves it to See all.
    let five: Vec<_> =
        ["Ada", "Bo", "Cy", "Dee", "Eli"].into_iter().map(from_musicbrainz).collect();

    store_members(&db, five.clone()).await;
    assert_eq!(notice_pages(&db).await, (None, None));

    let mut six = five;
    six.push(member("1", "Zed Member", &[]));
    store_members(&db, six).await;
    assert_eq!(notice_pages(&db).await, (None, page.clone()));

    store_members(&db, vec![member("1", "Zed Member", &[])]).await;
    assert_eq!(notice_pages(&db).await, (page.clone(), page));
}

/// The id of the member of `PERSON` named `name`.
async fn member_id(db: &Store, name: &str) -> String {
    rows(db, PERSON, BridgeMembershipSection::Members, 10)
        .await
        .into_iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("a member named {name}"))
        .person_id
}

fn names(rows: &[BridgePersonMember]) -> Vec<&str> {
    rows.iter().map(|row| row.name.as_str()).collect()
}

#[tokio::test]
async fn the_members_list_by_name_with_what_they_play() {
    let (db, _tmp) = band().await;
    let found = rows(&db, PERSON, BridgeMembershipSection::Members, 5).await;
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
    let found = rows(&db, &other, BridgeMembershipSection::MemberOf, 5).await;
    assert_eq!(names(&found), ["Person Name"]);
    assert_eq!(found[0].instruments, ["voice"]);
    assert_eq!(rows(&db, &other, BridgeMembershipSection::Members, 5).await, []);
}

#[tokio::test]
async fn a_window_from_a_key_its_start_and_the_count_agree() {
    let (db, _tmp) = band().await;
    assert_eq!(
        names(&rows(&db, PERSON, BridgeMembershipSection::Members, 2).await),
        ["Amy Member", "Other Name"]
    );
    let key = person_member_key_at(&db, PERSON, BridgeMembershipSection::Members, 1)
        .await
        .unwrap()
        .expect("a key");
    let from = subscribe_person_member_window(
        &db,
        PERSON,
        BridgeMembershipSection::Members,
        ListWindow { from: Some(key), limit: 5 },
    )
    .next_inline()
    .await
    .unwrap()
    .result
    .unwrap();
    assert_eq!(from.read.before.row, 1);
    assert_eq!(names_and_count(from), (vec!["Other Name".into(), "Zed Member".into()], 3));
    let count = subscribe_person_member_count(&db, PERSON, BridgeMembershipSection::Members)
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(count, 3);
    let other = member_id(&db, "Other Name").await;
    assert!(person_member_key_at(&db, &other, BridgeMembershipSection::Members, 0)
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn a_member_that_leaves_changes_a_short_window_and_its_count_together() {
    let (db, _tmp) = band().await;
    let mut live = subscribe_person_member_window(
        &db,
        PERSON,
        BridgeMembershipSection::Members,
        ListWindow { from: None, limit: 2 },
    );
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(names_and_count(first), (vec!["Amy Member".into(), "Other Name".into()], 3));

    store_members(
        &db,
        vec![
            member("1", "Zed Member", &["drums", "bass"]),
            member(OTHER_DISCOGS_ID, "Other Name", &["voice"]),
        ],
    )
    .await;
    let after = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a member that leaves wakes the window")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(names_and_count(after), (vec!["Other Name".into(), "Zed Member".into()], 2));
}
