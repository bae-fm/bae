//! A person's page's header, sections and merge preview.

use super::*;
use crate::reads::person_listing::subscribe_person_listing;
use crate::reads::person_members::subscribe_person_member_window;
use crate::types::{BridgeAlbumLayout, BridgeListedSection, BridgeMergeSection, BridgePersonHead};
use crate::types::{BridgeMembershipSection, BridgePersonRoleKey, BridgePersonSectionKind};
use bae_bridge_shared::{BridgeCreditRole, BridgeLookupCatalog};
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::person_fill::{FilledMemberships, PersonFill};
use bae_catalogs::person_sources::CatalogMembership;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;
use bae_store::ListWindow;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};

pub(crate) const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";
pub(crate) const OTHER: &str = "0a1b2c3d-0001-4000-8000-000000000002";
const LONE: &str = "0a1b2c3d-0001-4000-8000-0000000000aa";
const NOBODY: &str = "0a1b2c3d-0001-4000-8000-0000000000ff";
pub(crate) const ALBUM_OLD: &str = "0a1b2c3d-0002-4000-8000-000000000001";
pub(crate) const ALBUM_NEW: &str = "0a1b2c3d-0002-4000-8000-000000000002";
pub(crate) const ALBUM_GUEST: &str = "0a1b2c3d-0002-4000-8000-000000000003";
const ALBUM_OTHERS: &str = "0a1b2c3d-0002-4000-8000-000000000004";
pub(crate) const RELEASE_OLD: &str = "0a1b2c3d-0003-4000-8000-000000000001";
const RELEASE_NEW: &str = "0a1b2c3d-0003-4000-8000-000000000002";
pub(crate) const RELEASE_GUEST: &str = "0a1b2c3d-0003-4000-8000-000000000003";
const RELEASE_OTHERS: &str = "0a1b2c3d-0003-4000-8000-000000000004";
const TRACK_GUEST: &str = "0a1b2c3d-0004-4000-8000-000000000001";
const TRACK_NEW: &str = "0a1b2c3d-0004-4000-8000-000000000002";
const WORK: &str = "0a1b2c3d-0005-4000-8000-000000000001";
const PART: &str = "0a1b2c3d-0005-4000-8000-000000000002";

/// A person with two albums of their own, produced a third (a release credit)
/// and played piano on a track of the third and of their own newer album, plus
/// a writing credit on a work with a part, one more album by somebody else, and
/// a third person with nothing.
pub(crate) async fn seeded() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    let producer = (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Producer));
    let piano = (
        Catalog::MusicBrainz,
        CreditedAs { role: CreditRole::Performer(None), qualifiers: Vec::new() },
    );
    RecordsFixture::new()
        .artist(PERSON, "Person Name")
        .artist(OTHER, "Other Name")
        .artist(LONE, "Lone Name")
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

fn albums() -> BridgePersonSectionKind {
    BridgePersonSectionKind::Albums
}

fn works() -> BridgePersonSectionKind {
    BridgePersonSectionKind::Works
}

fn role(role: CreditRole) -> BridgePersonSectionKind {
    let credited = CreditedAs { role, qualifiers: Vec::new() };
    let columns = credited.columns();
    BridgePersonSectionKind::Role {
        role: BridgePersonRoleKey {
            role: columns.role.to_string(),
            role_words: columns.role_words,
        },
        heading: BridgeCreditRole::from_core(credited),
    }
}

fn piano() -> BridgePersonSectionKind {
    role(CreditRole::Performer(None))
}

fn producer() -> BridgePersonSectionKind {
    role(CreditRole::Kind(CreditRoleKind::Producer))
}

async fn head(db: &Store, artist: &str) -> Option<BridgePersonHead> {
    let mut query = subscribe_person_head(db);
    query.requests().set(Some(artist.to_string())).unwrap();
    let mut event = query.next_inline().await.unwrap();
    while event.request.as_deref() != Some(artist) {
        event = query.next_inline().await.unwrap();
    }
    event.result.unwrap()
}

/// A section of what the library holds alone, as a page lists it while no
/// catalog lists more.
fn held(
    kind: BridgePersonSectionKind,
    count: u64,
    shown: u64,
    most: u64,
    shows_see_all: bool,
) -> BridgeListedSection {
    BridgeListedSection { kind, count, held: count, shown, most, shows_see_all, discogs_page: None }
}

async fn sections(db: &Store, artist: &str, tiles_per_row: u64) -> Vec<BridgeListedSection> {
    sections_laid_out(db, artist, BridgeAlbumLayout::Tiles { per_row: tiles_per_row }).await
}

async fn sections_laid_out(
    db: &Store,
    artist: &str,
    layout: BridgeAlbumLayout,
) -> Vec<BridgeListedSection> {
    subscribe_person_listing(db, artist, layout)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
        .sections
}

#[tokio::test]
async fn a_page_lists_its_sections_with_their_counts_in_order() {
    let (db, _tmp) = seeded().await;
    let whole = |kind, count, most| held(kind, count, count, most, false);
    // The Works section counts the work, not the part beneath it, and shows
    // the rows of both.
    assert_eq!(
        sections(&db, PERSON, 3).await,
        [
            whole(albums(), 2, 6),
            held(works(), 1, 2, 5, false),
            whole(piano(), 2, 6),
            whole(producer(), 1, 6),
        ]
    );
}

#[tokio::test]
async fn a_person_with_no_credits_has_no_section_and_an_unknown_one_has_no_head() {
    let (db, _tmp) = seeded().await;
    assert!(sections(&db, NOBODY, 3).await.is_empty());
    assert!(head(&db, NOBODY).await.is_none());
}

#[tokio::test]
async fn the_head_names_the_person_and_links_their_catalog_records() {
    let (db, _tmp) = seeded().await;
    let found = head(&db, PERSON).await.expect("a head");
    assert_eq!(found.name, "Person Name");
    assert!(found.also_known_as.is_none());
    assert!(found.linked.is_empty());
    assert!(!found.opens_pictures());
    assert_eq!(found.unlinked, [BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs]);
    test_records(&db)
        .link_person_catalog_record(PERSON, bae_catalogs::catalog::LookupCatalog::Discogs, "77")
        .await
        .unwrap();
    let found = head(&db, PERSON).await.expect("a head");
    let linked: Vec<_> = found.linked.iter().map(|record| record.url.as_str()).collect();
    assert_eq!(linked, ["https://www.discogs.com/artist/77"]);
    assert!(found.opens_pictures());
    assert_eq!(found.unlinked, [BridgeLookupCatalog::MusicBrainz]);
    assert_eq!(person_linked_records(&db, PERSON).await.unwrap(), Some(found.linked));
}

/// The head hands over the "Also known as" names, or none when the person has
/// no other name.
#[tokio::test]
async fn the_head_lists_the_names_the_person_is_also_known_as() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    for name in ["Alias Two", "Alias One"] {
        records
            .edit_person(
                PERSON,
                bae_records::PersonEdit {
                    added_names: vec![bae_store::EnteredName::parse(name).unwrap()],
                    ..Default::default()
                },
            )
            .await
            .unwrap();
    }

    let names = head(&db, PERSON).await.expect("a head").also_known_as.expect("two other names");

    let keyed: Vec<_> = names.iter().map(|name| (name.key.as_str(), name.name.as_str())).collect();
    assert_eq!(keyed, [("alias one", "Alias One"), ("alias two", "Alias Two")]);
}

/// A name the person and an artist merged into them both have is one name,
/// listed with the merged artist's own name, which the merge made another
/// name of the person.
#[tokio::test]
async fn a_name_two_merged_artists_hold_is_listed_once() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    let name = bae_store::EnteredName::parse("Shared Alias").unwrap();
    for person in [PERSON, OTHER] {
        records
            .edit_person(
                person,
                bae_records::PersonEdit { added_names: vec![name.clone()], ..Default::default() },
            )
            .await
            .unwrap();
    }
    records.merge_people(PERSON, OTHER, bae_records::KeptName::This).await.unwrap();

    let found = head(&db, OTHER).await.expect("a head");

    let names: Vec<_> = found.also_known_as.unwrap().into_iter().map(|name| name.name).collect();
    assert_eq!(names, ["Other Name", "Shared Alias"]);
}

/// Removing a person's last other name leaves their header with none.
#[tokio::test]
async fn a_removed_other_name_leaves_the_head_with_none() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    let added = bae_store::EnteredName::parse("Alias Name").unwrap();
    records
        .edit_person(
            PERSON,
            bae_records::PersonEdit { added_names: vec![added], ..Default::default() },
        )
        .await
        .unwrap();
    records
        .edit_person(
            PERSON,
            bae_records::PersonEdit {
                name_changes: [("alias name".to_string(), bae_records::NameChange::Remove)].into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    assert!(head(&db, PERSON).await.expect("a head").also_known_as.is_none());
}

/// After a merge the survivor's page shows it under the kept name, and the
/// page of the artist merged away shows the survivor too.
#[tokio::test]
async fn a_merge_leaves_one_page_under_the_kept_name() {
    let (db, _tmp) = seeded().await;
    // `PERSON` has the smaller id and survives; the name kept is `OTHER`'s.
    test_records(&db).merge_people(OTHER, PERSON, bae_records::KeptName::This).await.unwrap();

    assert_eq!(head(&db, PERSON).await.expect("a head").name, "Other Name");
    assert_eq!(head(&db, OTHER).await.expect("a head").person_id, PERSON);
}

/// A section shows two rows of tiles, and **See all** when it lists more; the
/// page's width sets how many tiles a row holds.
#[tokio::test]
async fn a_section_shows_two_rows_of_tiles_and_offers_see_all_past_them() {
    let (db, _tmp) = seeded().await;
    // Two albums fill one row of one tile twice over.
    let one = sections(&db, PERSON, 1).await.remove(0);
    assert_eq!((one.kind, one.count, one.shown, one.shows_see_all), (albums(), 2, 2, false));
    let zero = sections(&db, PERSON, 0).await.remove(0);
    assert_eq!((zero.shown, zero.shows_see_all), (0, true));
}

/// The first of the works of [`seven_works`] in its title's order.
pub(crate) const FIRST_OF_SEVEN: &str = "0a1b2c3d-0005-4000-8000-000000000100";

/// A person who composed the parts of seven works, each with two parts, the
/// works' titles in order.
pub(crate) async fn seven_works() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    let mut fixture = RecordsFixture::new().artist(PERSON, "Person Name");
    for (at, title) in ["A", "B", "C", "D", "E", "F", "G"].into_iter().enumerate() {
        let work = format!("0a1b2c3d-0005-4000-8000-0000000001{at}0");
        let first = format!("0a1b2c3d-0005-4000-8000-0000000001{at}1");
        let second = format!("0a1b2c3d-0005-4000-8000-0000000001{at}2");
        fixture = fixture
            .work(&work, &format!("Work {title}"))
            .work_of_type(&first, &format!("Part {title}1"), "part")
            .work_of_type(&second, &format!("Part {title}2"), "part")
            .part(&work, &first)
            .part(&work, &second)
            .composer(&first, PERSON)
            .composer(&second, PERSON);
    }
    fixture.write(&test_records(&db)).await;
    (db, tmp)
}

/// The Works section shows the rows that cover its first five works with the
/// parts beneath them, and offers See all past five works.
#[tokio::test]
async fn the_works_section_shows_the_rows_of_its_first_five_works_and_their_parts() {
    let (db, _tmp) = seven_works().await;

    let found = sections(&db, PERSON, 3).await.remove(0);

    assert_eq!(found.kind, works());
    assert_eq!(found.count, 7);
    assert_eq!(found.shown, 15, "five works with two parts each, and the five works");
    assert!(found.shows_see_all);
}

async fn preview(
    db: &Store,
    first: &str,
    second: &str,
) -> Option<crate::types::BridgeMergePreview> {
    subscribe_merge_preview(db, first, second)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

/// The preview shows both people with their sections and counts, and the page
/// they become: every section either has, each once, in page order, with an
/// album both are on counted once.
#[tokio::test]
async fn the_preview_shows_both_people_and_the_sections_of_both() {
    let (db, _tmp) = seeded().await;

    let found = preview(&db, OTHER, PERSON).await.expect("both people are in the library");

    assert_eq!(
        (found.first.head.name.as_str(), found.second.head.name.as_str()),
        ("Other Name", "Person Name")
    );
    let section = |kind, count| BridgeMergeSection { kind, count };
    assert_eq!(found.first.sections, [section(albums(), 2)]);
    assert_eq!(
        found.second.sections,
        [section(albums(), 2), section(works(), 1), section(piano(), 2), section(producer(), 1)]
    );
    assert_eq!(
        found.merged.sections,
        [section(albums(), 4), section(works(), 1), section(piano(), 2), section(producer(), 1)]
    );
}

/// The merged page shows the main picture of the person with the smaller id,
/// and the other's when that person has none.
#[tokio::test]
async fn the_merged_page_shows_the_survivors_picture_else_the_others() {
    let (db, _tmp) = seeded().await;
    let picture = |first: &'static str, second: &'static str| {
        let db = db.clone();
        async move {
            preview(&db, first, second)
                .await
                .expect("a preview")
                .merged
                .picture
                .map(|picture| picture.id)
        }
    };
    assert_eq!(picture(PERSON, LONE).await, None);

    test_records(&db).keep_person_picture(LONE, b"picture".to_vec(), None).await.unwrap();

    // PERSON has the smaller id but no picture, so LONE's shows; with both
    // having one, the smaller id's does.
    assert_eq!(picture(PERSON, LONE).await.as_deref(), Some(LONE));
    test_records(&db).keep_person_picture(PERSON, b"picture".to_vec(), None).await.unwrap();
    assert_eq!(picture(LONE, PERSON).await.as_deref(), Some(PERSON));
}

/// A person the library lacks, or one merged away, has no preview.
#[tokio::test]
async fn a_missing_person_has_no_preview() {
    let (db, _tmp) = seeded().await;
    assert!(preview(&db, PERSON, NOBODY).await.is_none());
    test_records(&db).merge_people(PERSON, OTHER, bae_records::KeptName::This).await.unwrap();
    assert!(preview(&db, OTHER, LONE).await.is_none());
}

/// After the merge the page lists every credit of both people.
#[tokio::test]
async fn the_merged_page_lists_the_albums_of_both() {
    let (db, _tmp) = seeded().await;
    test_records(&db).merge_people(PERSON, OTHER, bae_records::KeptName::This).await.unwrap();

    let found = sections(&db, OTHER, 3).await;

    let both = found.iter().find(|section| section.kind == albums());
    assert_eq!(both.map(|section| section.count), Some(4));
}

/// The Discogs artist `OTHER` links.
const OTHER_DISCOGS_ID: &str = "3";

/// A member Discogs names as its artist `id`.
fn member(id: &str, name: &str) -> CatalogMembership {
    CatalogMembership {
        catalog: LookupCatalog::Discogs,
        id: id.to_string(),
        name: name.to_string(),
        instruments: Vec::new(),
    }
}

/// The Discogs artist `PERSON` links.
const PERSON_DISCOGS_ID: &str = "9";

/// Link `PERSON` to its Discogs record and store the `members` it names.
async fn store_members(db: &Store, members: Vec<CatalogMembership>) {
    test_records(db)
        .link_person_catalog_record(PERSON, LookupCatalog::Discogs, PERSON_DISCOGS_ID)
        .await
        .unwrap();
    let memberships = FilledMemberships { members: Some(members), bands: None };
    let fill = PersonFill { memberships, ..PersonFill::default() };
    test_records(db).fill_person_for_test(PERSON, fill).await;
}

/// The id of the first member of `PERSON`, by name.
async fn first_member(db: &Store) -> String {
    subscribe_person_member_window(
        db,
        PERSON,
        BridgeMembershipSection::Members,
        ListWindow { from: None, limit: 1 },
    )
    .next_inline()
    .await
    .expect("the query stays open")
    .result
    .unwrap()
    .read
    .rows
    .remove(0)
    .0
    .person_id
}

/// A band has a Members section after its works, and a member with no other
/// credit has only the Member of section.
#[tokio::test]
async fn a_band_lists_its_members_and_a_member_lists_its_bands() {
    let (db, _tmp) = seeded().await;
    test_records(&db)
        .link_person_catalog_record(OTHER, LookupCatalog::Discogs, OTHER_DISCOGS_ID)
        .await
        .unwrap();
    store_members(
        &db,
        vec![
            member("1", "Zed Member"),
            member("2", "Amy Member"),
            member(OTHER_DISCOGS_ID, "Other Name"),
        ],
    )
    .await;

    let kinds: Vec<_> = sections(&db, PERSON, 3)
        .await
        .into_iter()
        .map(|section| (section.kind, section.count))
        .collect();

    assert_eq!(kinds[..3], [(albums(), 2), (works(), 1), (BridgePersonSectionKind::Members, 3)]);
    assert!(sections(&db, OTHER, 3).await.iter().any(|section| {
        section.kind == BridgePersonSectionKind::MemberOf && section.count == 1
    }));
    let amy = first_member(&db).await;
    assert_eq!(
        sections(&db, &amy, 3).await,
        [held(BridgePersonSectionKind::MemberOf, 1, 1, 5, false)]
    );
}

/// A section says how many the page shows of it at most, also when it lists
/// fewer: for albums and a role two rows of tiles, or five rows on a page that
/// lists albums as rows, else five rows.
#[tokio::test]
async fn a_section_says_how_many_the_page_shows_of_it_at_most() {
    let (db, _tmp) = seeded().await;
    store_members(&db, vec![member("1", "Zed Member")]).await;

    let most: Vec<_> = sections(&db, PERSON, 4)
        .await
        .into_iter()
        .map(|section| (section.kind, section.most))
        .collect();
    let amy = first_member(&db).await;

    assert_eq!(
        most,
        [
            (albums(), 8),
            (works(), 5),
            (BridgePersonSectionKind::Members, 5),
            (piano(), 8),
            (producer(), 8),
        ]
    );
    let as_rows: Vec<_> = sections_laid_out(&db, PERSON, BridgeAlbumLayout::Rows)
        .await
        .into_iter()
        .map(|section| section.most)
        .collect();
    assert_eq!(as_rows, [5, 5, 5, 5, 5]);
    let member_of = sections(&db, &amy, 4).await.remove(0);
    assert_eq!((member_of.kind, member_of.most), (BridgePersonSectionKind::MemberOf, 5));
}

#[tokio::test]
async fn a_members_section_shows_five_rows_and_offers_see_all_past_them() {
    let (db, _tmp) = seeded().await;
    let many: Vec<_> = (0..7)
        .map(|number| member(&format!("{}", 100 + number), &format!("Member {number}")))
        .collect();
    store_members(&db, many).await;

    let section = sections(&db, PERSON, 3)
        .await
        .into_iter()
        .find(|section| section.kind == BridgePersonSectionKind::Members)
        .expect("a Members section");

    assert_eq!((section.count, section.shown, section.shows_see_all), (7, 5, true));
}
