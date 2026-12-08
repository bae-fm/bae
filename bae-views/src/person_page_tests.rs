//! A person's page's reads: the header, the sections the page has with their
//! counts, and each section's window of rows.

use crate::composer_detail::PageParts;
use crate::person_page::{PersonSection, PersonSectionKind};
use crate::*;
use bae_catalogs::catalog::Catalog;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};

pub(crate) const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";
pub(crate) const OTHER: &str = "0a1b2c3d-0001-4000-8000-000000000002";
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
pub(crate) async fn seeded() -> (Store, bae_util::test_files::TestFolder) {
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
        .subscribe_person_sections(artist, 3)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

#[tokio::test]
async fn a_page_lists_its_sections_with_their_counts_in_order() {
    let (db, _tmp) = seeded().await;
    let found = sections(&db, PERSON).await;
    let role = |kind: PersonSectionKind, count: u64| PersonSection {
        kind,
        count,
        shown: count,
        shows_see_all: false,
    };
    // The Works section counts the work, not the part beneath it, and shows
    // the rows of both.
    assert_eq!(
        found,
        vec![
            role(PersonSectionKind::Albums, 2),
            PersonSection {
                kind: PersonSectionKind::Works,
                count: 1,
                shown: 2,
                shows_see_all: false
            },
            role(PersonSectionKind::Role(CreditRole::Performer(None)), 2),
            role(PersonSectionKind::Role(CreditRole::Kind(CreditRoleKind::Producer)), 1),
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
    assert!(head.also_known_as.is_none());
    assert!(head.linked.is_empty());
    assert_eq!(head.unlinked, bae_catalogs::catalog::LookupCatalog::ALL);
    test_records(&db)
        .link_person_catalog_record_for_test(
            PERSON,
            bae_catalogs::catalog::LookupCatalog::Discogs,
            "77",
        )
        .await
        .unwrap();
    let head = live.next_inline().await.unwrap().result.unwrap().expect("a head");
    let linked: Vec<_> = head.linked.iter().map(|record| record.url.as_str()).collect();
    assert_eq!(linked, ["https://www.discogs.com/artist/77"]);
    assert_eq!(head.unlinked, [bae_catalogs::catalog::LookupCatalog::MusicBrainz]);
}

/// The albums of a section from its top, at most `limit`, by id.
async fn album_ids(db: &Store, kind: &PersonSectionKind, limit: u64) -> Vec<String> {
    let views = LibraryViews::new(db.clone());
    let read = views
        .subscribe_person_album_window(PERSON, kind, ListWindow { from: None, limit })
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    read.rows.into_iter().map(|(album, _key)| album.album.id).collect()
}

#[tokio::test]
async fn the_albums_window_runs_by_year_and_cuts_at_its_limit() {
    let (db, _tmp) = seeded().await;
    assert_eq!(album_ids(&db, &PersonSectionKind::Albums, 1).await, [ALBUM_OLD]);
    assert_eq!(album_ids(&db, &PersonSectionKind::Albums, 5).await, [ALBUM_OLD, ALBUM_NEW]);
    let views = LibraryViews::new(db.clone());
    let count = views
        .subscribe_person_album_count(PERSON, &PersonSectionKind::Albums)
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(count, 2);
}

#[tokio::test]
async fn a_window_from_a_key_and_the_position_of_a_key_agree() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let kind = PersonSectionKind::Albums;
    let key = views.person_album_key_at(PERSON, &kind, 1).await.unwrap().expect("a key");
    let read = views
        .subscribe_person_album_window(
            PERSON,
            &kind,
            ListWindow { from: Some(key.clone()), limit: 5 },
        )
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    let ids: Vec<_> = read.rows.into_iter().map(|(album, _)| album.album.id).collect();
    assert_eq!(ids, [ALBUM_NEW]);
    let before = views
        .subscribe_person_album_position(PERSON, &kind, key)
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    assert_eq!(before, 1);
}

#[tokio::test]
async fn a_role_section_lists_each_album_once_whichever_credit_holds_the_role() {
    let (db, _tmp) = seeded().await;
    let piano = PersonSectionKind::Role(CreditRole::Performer(None));
    assert_eq!(album_ids(&db, &piano, 5).await, [ALBUM_GUEST, ALBUM_NEW]);
}

#[tokio::test]
async fn the_works_window_lists_each_work_with_its_parts_beneath() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let read = views
        .subscribe_person_works_window(PERSON, ListWindow { from: None, limit: 5 })
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    let works: Vec<_> = read
        .rows
        .into_iter()
        .map(|(row, _key)| (row.work.work.id, row.part, row.page_work_id))
        .collect();
    assert_eq!(
        works,
        [(WORK.to_string(), false, WORK.to_string()), (PART.to_string(), true, WORK.to_string())]
    );
    let count = views
        .subscribe_composer_detail_count(PERSON, PageParts::WorksOnly)
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(count, 2);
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
    let views = LibraryViews::new(db.clone());
    let kept = views.subscribe_person_pictures(PERSON).next_inline().await.unwrap().unwrap();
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
    let one = views
        .subscribe_person_picture(PERSON, &second)
        .next_inline()
        .await
        .unwrap()
        .unwrap()
        .expect("the person keeps the picture");
    assert_eq!((one.picture_id.as_str(), one.is_main), (second.as_str(), false));
    assert!(views
        .subscribe_person_picture(PERSON, "no-such-picture")
        .next_inline()
        .await
        .unwrap()
        .unwrap()
        .is_none());
    // A source picture is kept once a kept picture copies its address.
    let asked =
        vec!["https://example.test/q.jpg".to_string(), "https://example.test/p.jpg".to_string()];
    let mut query = views.subscribe_source_pictures_kept(PERSON);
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
        let views = views.clone();
        async move {
            views.subscribe_source_picture_kept(PERSON, url).next_inline().await.unwrap().unwrap()
        }
    };
    assert!(is_kept("https://example.test/p.jpg").await);
    assert!(!is_kept("https://example.test/q.jpg").await);
    let head = views
        .subscribe_person_head(Some(PERSON.into()))
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap()
        .expect("a head");
    assert_eq!(head.picture.map(|picture| picture.id), Some(PERSON.to_string()));
}

fn picked(text: &str, source: bae_records::PersonSource) -> Option<bae_records::BioEdit> {
    Some(bae_records::BioEdit { text: text.to_string(), picked: Some(source) })
}

fn english_bio() -> bae_records::LanguageTextEdit {
    bae_records::LanguageTextEdit {
        language: "en".to_string(),
        bio: picked("A bio.", bae_records::PersonSource::Wikipedia),
        links: Some(bae_records::LinksEdit {
            urls: vec!["https://en.wikipedia.org/wiki/X".to_string()],
            source: None,
        }),
    }
}

fn edit_with(texts: Vec<bae_records::LanguageTextEdit>) -> bae_records::PersonEdit {
    bae_records::PersonEdit { texts, ..bae_records::PersonEdit::default() }
}

fn german_bio() -> bae_records::LanguageTextEdit {
    bae_records::LanguageTextEdit {
        language: "de".to_string(),
        bio: picked("Eine Biografie.", bae_records::PersonSource::Wikipedia),
        links: None,
    }
}

fn british_bio() -> bae_records::LanguageTextEdit {
    bae_records::LanguageTextEdit {
        language: "en-GB".to_string(),
        bio: picked("A British bio.", bae_records::PersonSource::Discogs),
        links: Some(bae_records::LinksEdit {
            urls: vec!["https://example.test/gb".to_string()],
            source: None,
        }),
    }
}

async fn shown_text(views: &LibraryViews, device: &str) -> crate::person_page::PersonShownText {
    views.subscribe_person_shown_text(PERSON, device).unwrap().next_inline().await.unwrap().unwrap()
}

async fn set_languages(db: &Store, tags: &[&str]) {
    bae_members::Profiles::new(db.clone(), coven::FileBudget::for_test())
        .set_library_languages(tags.iter().map(|tag| tag.to_string()).collect())
        .await
        .unwrap();
}

/// The page shows the text of the device's language when it is a library
/// language, matching the exact tag first and then the primary subtag, and
/// otherwise the text of the library's first language. A language with no
/// links has no links.
#[tokio::test]
async fn the_shown_text_follows_the_device_language() {
    let (db, _tmp) = seeded().await;
    set_languages(&db, &["en", "de"]).await;
    test_records(&db)
        .edit_person(PERSON, edit_with(vec![english_bio(), german_bio()]))
        .await
        .unwrap();
    let views = LibraryViews::new(db.clone());

    let german = shown_text(&views, "de-AT").await;
    assert_eq!(german.bio.as_ref().unwrap().text, "Eine Biografie.");
    assert!(german.links.is_none(), "the German text has no links");

    let english = shown_text(&views, "en-US").await;
    assert_eq!(english.bio.as_ref().unwrap().text, "A bio.");
    assert_eq!(english.links.as_ref().unwrap().len(), 1);

    let other = shown_text(&views, "fr").await;
    assert_eq!(other.bio.as_ref().unwrap().text, "A bio.", "a device language the library lacks");
}

/// A device language matches a library language by its exact tag before one
/// with the same primary subtag, and by the primary subtag when no tag is
/// exact.
#[tokio::test]
async fn an_exact_tag_beats_a_primary_subtag() {
    let (db, _tmp) = seeded().await;
    set_languages(&db, &["de", "en-GB", "en"]).await;
    test_records(&db)
        .edit_person(PERSON, edit_with(vec![english_bio(), british_bio()]))
        .await
        .unwrap();
    let views = LibraryViews::new(db.clone());

    assert_eq!(shown_text(&views, "en").await.bio.unwrap().text, "A bio.");
    assert_eq!(shown_text(&views, "en-GB").await.bio.unwrap().text, "A British bio.");
    // No exact tag: the first library language with the primary subtag.
    assert_eq!(shown_text(&views, "en-AU").await.bio.unwrap().text, "A British bio.");
}

/// A person with nothing kept in the shown language shows no bio and no
/// links.
#[tokio::test]
async fn a_person_with_no_text_in_the_shown_language_shows_none() {
    let (db, _tmp) = seeded().await;
    set_languages(&db, &["de", "en"]).await;
    test_records(&db).edit_person(PERSON, edit_with(vec![english_bio()])).await.unwrap();
    let views = LibraryViews::new(db.clone());

    let shown = shown_text(&views, "de").await;

    assert!(shown.bio.is_none() && shown.links.is_none());
}

/// The head hands over the "Also credited as" names, or none when the
/// person's credits print no other name.
#[tokio::test]
async fn the_head_lists_the_names_the_person_is_also_credited_as() {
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
    let views = LibraryViews::new(db.clone());

    let head = views
        .subscribe_person_head(Some(PERSON.into()))
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap()
        .expect("a head");

    let names = head.also_known_as.expect("two other names");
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
    records
        .edit_person(
            PERSON,
            bae_records::PersonEdit { added_names: vec![name.clone()], ..Default::default() },
        )
        .await
        .unwrap();
    records
        .edit_person(
            OTHER,
            bae_records::PersonEdit { added_names: vec![name.clone()], ..Default::default() },
        )
        .await
        .unwrap();
    records.merge_people(PERSON, OTHER, bae_records::KeptName::This).await.unwrap();

    let head = LibraryViews::new(db.clone())
        .subscribe_person_head(Some(OTHER.into()))
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap()
        .expect("a head");

    let names: Vec<_> = head.also_known_as.unwrap().into_iter().map(|name| name.name).collect();
    assert_eq!(names, ["Other Name", "Shared Alias"]);
}

/// A section shows two rows of tiles, and **See all** when it lists more;
/// the page's width sets how many tiles a row holds.
#[tokio::test]
async fn a_section_shows_two_rows_of_tiles_and_offers_see_all_past_them() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());

    let first = |tiles_per_row| {
        let views = views.clone();
        async move {
            views
                .subscribe_person_sections(PERSON, tiles_per_row)
                .next_inline()
                .await
                .unwrap()
                .unwrap()
                .remove(0)
        }
    };
    // Two albums fill one row of one tile twice over.
    let one = first(1).await;
    assert_eq!(
        (one.kind, one.count, one.shown, one.shows_see_all),
        (PersonSectionKind::Albums, 2, 2, false)
    );
    let zero = first(0).await;
    assert_eq!((zero.shown, zero.shows_see_all), (0, true));
}

/// The Works list counts works as its items, not the parts beneath them.
#[tokio::test]
async fn the_works_list_counts_works_as_its_items() {
    let (db, _tmp) = seeded().await;
    let count = LibraryViews::new(db.clone())
        .subscribe_person_works_count(PERSON)
        .next_inline()
        .await
        .unwrap()
        .unwrap();

    assert_eq!((count.rows, count.items), (2, 1));
}

/// The Works section shows the rows that cover its first five works with the
/// parts beneath them, and offers See all past five works.
#[tokio::test]
async fn the_works_section_shows_the_rows_of_its_first_five_works_and_their_parts() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let mut fixture = RecordsFixture::new().artist(PERSON, "Person Name");
    // Seven works, each with two parts; titles in order.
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

    let works = sections(&db, PERSON).await.remove(0);

    assert_eq!(works.kind, PersonSectionKind::Works);
    assert_eq!(works.count, 7);
    assert_eq!(works.shown, 15, "five works with two parts each, and the five works");
    assert!(works.shows_see_all);
}
