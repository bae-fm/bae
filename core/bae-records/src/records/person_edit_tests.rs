//! A person's edit: the name, the other names and each language's bio and
//! links, in one write.

use super::*;
use crate::records::person_names::OtherNamesOfPersonParams;
use crate::test_fixtures::library::RecordsFixture;

const PERSON: &str = "1a000000-0000-4000-8000-000000000001";
const OTHER: &str = "2b000000-0000-4000-8000-000000000002";
const ABSENT: &str = "9f000000-0000-4000-8000-000000000009";
const ALBUM: &str = "3c000000-0000-4000-8000-000000000003";

fn entered(name: &str) -> bae_store::EnteredName {
    bae_store::EnteredName::parse(name).unwrap()
}

/// A name set with no source picked.
fn name_edit(name: &str) -> NameEdit {
    NameEdit { name: entered(name), source: None }
}

/// `edit` with its links picked from `source`.
fn sourced(mut edit: LanguageTextEdit, source: PersonSource) -> LanguageTextEdit {
    edit.links.as_mut().expect("an edit of the links").source = Some(source);
    edit
}

fn key(name: &str) -> String {
    OtherName::of(name).key
}

async fn person() -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new().artist(PERSON, "Some Name").write(&records).await;
    (records, temp)
}

/// A person credited on an album, printing "Alias One" there.
async fn credited_person() -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new()
        .artist(PERSON, "Some Name")
        .album(ALBUM, "Album Title", None, &[PERSON])
        .edit(|rows| rows.album_people[0].credit = Some(OtherName::of("Alias One")))
        .write(&records)
        .await;
    (records, temp)
}

/// A change of one language that picks a source for its bio, as the source
/// menu does.
fn text(language: &str, bio: Option<(&str, PersonSource)>, links: &[&str]) -> LanguageTextEdit {
    LanguageTextEdit {
        language: language.to_string(),
        bio: Some(match bio {
            Some((text, source)) => BioEdit { text: text.to_string(), picked: Some(source) },
            None => BioEdit { text: String::new(), picked: None },
        }),
        links: Some(LinksEdit {
            urls: links.iter().map(ToString::to_string).collect(),
            source: None,
        }),
    }
}

/// A bio typed into the field, no source picked.
fn typed(text: &str) -> Option<BioEdit> {
    Some(BioEdit { text: text.to_string(), picked: None })
}

fn english_edit(bio: Option<BioEdit>, links: Option<&[&str]>) -> LanguageTextEdit {
    LanguageTextEdit {
        language: "en".to_string(),
        bio,
        links: links.map(|links| LinksEdit {
            urls: links.iter().map(ToString::to_string).collect(),
            source: None,
        }),
    }
}

fn edit(texts: Vec<LanguageTextEdit>) -> PersonEdit {
    PersonEdit { texts, ..PersonEdit::default() }
}

fn names(changes: Vec<(&str, NameChange)>, added: &[&str]) -> PersonEdit {
    PersonEdit {
        name_changes: changes.into_iter().map(|(name, change)| (key(name), change)).collect(),
        added_names: added.iter().map(|name| entered(name)).collect(),
        ..PersonEdit::default()
    }
}

fn rename(to: &str) -> NameChange {
    NameChange::Rename(entered(to))
}

async fn stored(records: &Records, artist: &str) -> Vec<LanguageText> {
    let rows =
        records.store.read_rows(TextsOfPersonParams { artist: artist.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.text.into_language()).collect()
}

async fn link_ids(records: &Records) -> Vec<String> {
    let rows = records
        .store
        .read_rows(LinkIdsOfPersonParams { artist: PERSON.to_string() })
        .await
        .unwrap();
    rows.into_iter().map(|row| row.id).collect()
}

async fn other_names(records: &Records, artist: &str) -> Vec<String> {
    let rows = records
        .store
        .read_rows(OtherNamesOfPersonParams { artist: artist.to_string() })
        .await
        .unwrap();
    rows.into_iter()
        .flat_map(|row| row.listed.into_names().0)
        .map(|name| name.credit.name)
        .collect()
}

/// The names the albums `artist` credits print.
async fn printed(records: &Records, album: &str) -> Vec<String> {
    let credits = records.get_people_for_album(album).await.unwrap();
    credits.iter().map(|credit| credit.printed().to_string()).collect()
}

fn english(bio: &str, source: &str, links: &[&str]) -> LanguageText {
    LanguageText {
        language: "en".to_string(),
        bio: Some(PersonBio {
            text: bio.to_string(),
            source: PersonSource::from_key(source).unwrap(),
        }),
        links_source: None,
        links: links.iter().map(ToString::to_string).collect(),
    }
}

/// A person with an English bio from Wikipedia and one link.
async fn with_english() -> (Records, bae_util::test_files::TestFolder) {
    let (records, temp) = person().await;
    records
        .edit_person(
            PERSON,
            edit(vec![text(
                "en",
                Some(("A bio.", PersonSource::Wikipedia)),
                &["https://example.com/a"],
            )]),
        )
        .await
        .unwrap();
    (records, temp)
}

/// Each language keeps its own bio, its source and its links in the order
/// given; the languages list in tag order.
#[tokio::test]
async fn each_language_keeps_its_bio_and_links() {
    let (records, _temp) = person().await;

    records
        .edit_person(
            PERSON,
            edit(vec![
                text(
                    "ru",
                    Some(("Био.", PersonSource::MusicBrainz)),
                    &["https://ru.wikipedia.org/wiki/X"],
                ),
                text(
                    "en",
                    Some(("A bio.", PersonSource::Wikipedia)),
                    &["https://en.wikipedia.org/wiki/X", "https://example.com/a"],
                ),
            ]),
        )
        .await
        .unwrap();

    let kept = stored(&records, PERSON).await;
    assert_eq!(
        kept[0],
        english(
            "A bio.",
            "wikipedia",
            &["https://en.wikipedia.org/wiki/X", "https://example.com/a"]
        )
    );
    assert_eq!(kept[1].language, "ru");
    assert_eq!(kept[1].bio.as_ref().map(|bio| bio.source), Some(PersonSource::MusicBrainz));
    assert_eq!(kept.len(), 2);
}

/// What an edit leaves out stays: a language it doesn't name, and within a
/// language the field it doesn't change.
#[tokio::test]
async fn what_an_edit_leaves_out_stays() {
    let (records, _temp) = with_english().await;
    records
        .edit_person(PERSON, edit(vec![text("de", Some(("Bio.", PersonSource::Discogs)), &[])]))
        .await
        .unwrap();

    records
        .edit_person(PERSON, edit(vec![english_edit(None, Some(&["https://example.com/b"]))]))
        .await
        .unwrap();

    let kept = stored(&records, PERSON).await;
    assert_eq!(kept[0].language, "de");
    assert_eq!(kept[1], english("A bio.", "wikipedia", &["https://example.com/b"]));

    records.edit_person(PERSON, edit(vec![english_edit(typed("New words."), None)])).await.unwrap();

    assert_eq!(
        stored(&records, PERSON).await[1],
        english("New words.", "wikipedia", &["https://example.com/b"])
    );
}

/// A bio keeps its source unless the person picks one, even for the same
/// words, and the words are trimmed.
#[tokio::test]
async fn a_picked_source_replaces_the_bios_source() {
    let (records, _temp) = with_english().await;
    let picked = BioEdit { text: "  A bio.\n".to_string(), picked: Some(PersonSource::Discogs) };

    records.edit_person(PERSON, edit(vec![english_edit(Some(picked), None)])).await.unwrap();

    assert_eq!(
        stored(&records, PERSON).await,
        [english("A bio.", "discogs", &["https://example.com/a"])]
    );
}

/// A bio typed where the person keeps none has no source, and every bio
/// comes from one, so the write refuses it.
#[tokio::test]
async fn a_new_bio_with_no_source_is_refused() {
    let (records, _temp) = person().await;
    let edit = PersonEdit {
        name: Some(name_edit("Renamed")),
        texts: vec![english_edit(typed("Typed words."), None)],
        ..PersonEdit::default()
    };

    let refused = records.edit_person(PERSON, edit).await;

    assert!(
        matches!(
            &refused,
            Err(WriteError::Refused(PersonEditRefusal::BioWithoutSource(language)))
                if language == "en"
        ),
        "{refused:?}"
    );
    assert_eq!(records.find_person_by_id(PERSON).await.unwrap().unwrap().name, "Some Name");
}

/// An edit that gives the person what they keep rewrites nothing.
#[tokio::test]
async fn an_edit_that_changes_nothing_rewrites_nothing() {
    let (records, _temp) = with_english().await;
    let before = link_ids(&records).await;

    records
        .edit_person(
            PERSON,
            edit(vec![english_edit(typed("A bio."), Some(&[" https://example.com/a ", " "]))]),
        )
        .await
        .unwrap();

    assert_eq!(link_ids(&records).await, before);
}

/// A language left with no bio and no links keeps nothing.
#[tokio::test]
async fn a_cleared_language_keeps_nothing() {
    let (records, _temp) = with_english().await;

    records.edit_person(PERSON, edit(vec![text("en", None, &[])])).await.unwrap();

    assert!(stored(&records, PERSON).await.is_empty());
}

/// A language with links and no bio is kept.
#[tokio::test]
async fn links_stay_without_a_bio() {
    let (records, _temp) = person().await;
    records
        .edit_person(PERSON, edit(vec![text("en", None, &["https://example.com/a"])]))
        .await
        .unwrap();
    let kept = stored(&records, PERSON).await;
    assert_eq!((kept[0].bio.as_ref(), kept[0].links.len()), (None, 1));
}

/// A tag is stored in its canonical form, so "EN" and "en" are one language.
#[tokio::test]
async fn a_language_tag_is_stored_canonically() {
    let (records, _temp) = person().await;
    records
        .edit_person(
            PERSON,
            edit(vec![text("PT-br", Some(("Bio.", PersonSource::Wikipedia)), &[])]),
        )
        .await
        .unwrap();
    assert_eq!(stored(&records, PERSON).await[0].language, "pt-BR");
}

/// A refused edit changes nothing: a link that is no web address, a tag that
/// is no language, one language twice, or an artist the library lacks.
#[tokio::test]
async fn a_refused_edit_writes_nothing() {
    let (records, _temp) = person().await;
    let named =
        |texts| PersonEdit { name: Some(name_edit("Renamed")), texts, ..PersonEdit::default() };

    let bad_link = named(vec![text("en", None, &["not a link"])]);
    assert!(matches!(
        records.edit_person(PERSON, bad_link).await,
        Err(WriteError::Refused(PersonEditRefusal::InvalidLink(_)))
    ));
    let bad_tag = named(vec![text("not a tag", None, &[])]);
    assert!(matches!(
        records.edit_person(PERSON, bad_tag).await,
        Err(WriteError::Refused(PersonEditRefusal::InvalidLanguage(_)))
    ));
    let twice = named(vec![text("en", None, &[]), text("EN", None, &[])]);
    assert!(matches!(
        records.edit_person(PERSON, twice).await,
        Err(WriteError::Refused(PersonEditRefusal::InvalidLanguage(_)))
    ));
    assert!(matches!(
        records.edit_person(ABSENT, named(vec![])).await,
        Err(WriteError::Refused(PersonEditRefusal::PersonMissing(_)))
    ));
    assert_eq!(records.find_person_by_id(PERSON).await.unwrap().unwrap().name, "Some Name");
}

/// The name changes only when the edit gives one.
#[tokio::test]
async fn an_edit_with_no_name_keeps_the_name() {
    let (records, _temp) = person().await;

    records.edit_person(PERSON, PersonEdit::default()).await.unwrap();

    assert_eq!(records.find_person_by_id(PERSON).await.unwrap().unwrap().name, "Some Name");
}

/// The name, the other names and the texts change in one write: a name is
/// added, and a renamed or removed name changes every credit linking it.
#[tokio::test]
async fn the_name_and_other_names_change_in_the_same_write() {
    let (records, _temp) = credited_person().await;
    records
        .edit_person(
            PERSON,
            crate::PersonEdit { added_names: vec![entered("Alias Two")], ..Default::default() },
        )
        .await
        .unwrap();

    records
        .edit_person(
            PERSON,
            PersonEdit {
                name: Some(name_edit("New Name")),
                name_changes: [
                    (key("Alias One"), rename("Alias Uno")),
                    (key("Alias Two"), NameChange::Remove),
                ]
                .into(),
                added_names: vec![entered("Alias Three")],
                texts: vec![text("en", Some(("A bio.", PersonSource::Wikipedia)), &[])],
            },
        )
        .await
        .unwrap();

    assert_eq!(records.find_person_by_id(PERSON).await.unwrap().unwrap().name, "New Name");
    assert_eq!(other_names(&records, PERSON).await, ["Alias Three", "Alias Uno"]);
    assert_eq!(printed(&records, ALBUM).await, ["Alias Uno"]);
    assert_eq!(stored(&records, PERSON).await.len(), 1);
}

/// A name added that the person already goes by, their own or another, adds
/// nothing.
#[tokio::test]
async fn an_added_name_the_person_goes_by_adds_nothing() {
    let (records, _temp) = person().await;
    records
        .edit_person(
            PERSON,
            crate::PersonEdit { added_names: vec![entered("Alias One")], ..Default::default() },
        )
        .await
        .unwrap();

    records
        .edit_person(PERSON, names(vec![], &["some name", "alias one", "Alias Two"]))
        .await
        .unwrap();

    assert_eq!(other_names(&records, PERSON).await, ["Alias One", "Alias Two"]);
}

/// Two names can trade places in one write, each credit following the name it
/// printed.
#[tokio::test]
async fn two_names_trade_places() {
    let (records, _temp) = credited_person().await;
    records
        .edit_person(
            PERSON,
            crate::PersonEdit { added_names: vec![entered("Alias Two")], ..Default::default() },
        )
        .await
        .unwrap();

    records
        .edit_person(
            PERSON,
            names(
                vec![("Alias One", rename("Alias Two")), ("Alias Two", rename("Alias One"))],
                &[],
            ),
        )
        .await
        .unwrap();

    assert_eq!(other_names(&records, PERSON).await, ["Alias One", "Alias Two"]);
    assert_eq!(printed(&records, ALBUM).await, ["Alias Two"]);
}

/// A name renamed to one the same edit removes takes its place: the removed
/// name's credits print the person's own name, and the renamed name's print
/// the new one.
#[tokio::test]
async fn a_name_takes_the_place_of_one_removed_with_it() {
    let (records, _temp) = credited_person().await;
    records
        .edit_person(
            PERSON,
            crate::PersonEdit { added_names: vec![entered("Alias Two")], ..Default::default() },
        )
        .await
        .unwrap();

    records
        .edit_person(
            PERSON,
            names(vec![("Alias One", rename("ALIAS TWO")), ("Alias Two", NameChange::Remove)], &[]),
        )
        .await
        .unwrap();

    assert_eq!(other_names(&records, PERSON).await, ["ALIAS TWO"]);
    assert_eq!(printed(&records, ALBUM).await, ["ALIAS TWO"]);
}

/// A name renamed to another the person keeps joins that one, as it is
/// spelled.
#[tokio::test]
async fn a_name_renamed_to_another_joins_it() {
    let (records, _temp) = credited_person().await;
    records
        .edit_person(
            PERSON,
            crate::PersonEdit { added_names: vec![entered("Alias Two")], ..Default::default() },
        )
        .await
        .unwrap();

    records
        .edit_person(PERSON, names(vec![("Alias One", rename("alias two"))], &[]))
        .await
        .unwrap();

    assert_eq!(other_names(&records, PERSON).await, ["Alias Two"]);
    assert_eq!(printed(&records, ALBUM).await, ["Alias Two"]);
}

/// A name renamed to the name the edit gives the person is no other name: its
/// credits print the person's own.
#[tokio::test]
async fn a_name_renamed_to_the_new_own_name_prints_it() {
    let (records, _temp) = credited_person().await;

    records
        .edit_person(
            PERSON,
            PersonEdit {
                name: Some(name_edit("New Name")),
                ..names(vec![("Alias One", rename("new name"))], &[])
            },
        )
        .await
        .unwrap();

    assert!(other_names(&records, PERSON).await.is_empty());
    assert_eq!(printed(&records, ALBUM).await, ["New Name"]);
}

/// A change to a name the person no longer holds is refused, and nothing of
/// the edit lands.
#[tokio::test]
async fn a_change_to_a_name_no_longer_held_is_refused() {
    let (records, _temp) = person().await;
    let edit = PersonEdit {
        name: Some(name_edit("Renamed")),
        ..names(vec![("Gone Name", rename("Alias"))], &["Added"])
    };

    let refused = records.edit_person(PERSON, edit).await;

    assert!(
        matches!(&refused, Err(WriteError::Refused(PersonEditRefusal::OtherNameMissing { .. }))),
        "{refused:?}"
    );
    assert_eq!(records.find_person_by_id(PERSON).await.unwrap().unwrap().name, "Some Name");
    assert!(other_names(&records, PERSON).await.is_empty());
}

/// A person's other names are those of the artists merged into them too: one
/// both hold is one name, and a change reaches every credit printing it.
#[tokio::test]
async fn a_change_reaches_the_names_of_artists_merged_into_the_person() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let merged_album = "4d000000-0000-4000-8000-000000000004";
    RecordsFixture::new()
        .artist(PERSON, "Some Name")
        .artist(OTHER, "Merged Name")
        .album(ALBUM, "Album Title", None, &[PERSON])
        .album(merged_album, "Merged Album", None, &[OTHER])
        .edit(|rows| {
            rows.album_people[0].credit = Some(OtherName::of("Shared Alias"));
            rows.album_people[1].credit = Some(OtherName::of("Shared Alias"));
        })
        .write(&records)
        .await;
    records
        .edit_person(
            OTHER,
            crate::PersonEdit { added_names: vec![entered("Only Merged")], ..Default::default() },
        )
        .await
        .unwrap();
    records.merge_people(PERSON, OTHER, crate::KeptName::This).await.unwrap();
    assert_eq!(other_names(&records, PERSON).await, ["Merged Name", "Only Merged", "Shared Alias"]);

    records
        .edit_person(
            PERSON,
            names(
                vec![("Shared Alias", rename("New Alias")), ("Only Merged", NameChange::Remove)],
                &["Only Merged Too"],
            ),
        )
        .await
        .unwrap();

    assert_eq!(
        other_names(&records, PERSON).await,
        ["Merged Name", "New Alias", "Only Merged Too"]
    );
    assert_eq!(printed(&records, ALBUM).await, ["New Alias"]);
    assert_eq!(printed(&records, merged_album).await, ["New Alias"]);
}

/// One person's texts are none of another's.
#[tokio::test]
async fn the_texts_of_two_people_stay_apart() {
    let (records, _temp) = with_english().await;
    RecordsFixture::new().artist(OTHER, "Other").write(&records).await;
    assert!(stored(&records, OTHER).await.is_empty());
}

/// A page shows each link with the site it goes to, in the order given.
#[tokio::test]
async fn a_page_reads_each_link_with_its_site() {
    use bae_types::person_link::LinkSite;
    let (records, _temp) = person().await;
    records
        .edit_person(
            PERSON,
            edit(vec![text(
                "en",
                Some(("A bio.", PersonSource::Discogs)),
                &["https://example.com/a", "https://en.wikipedia.org/wiki/X"],
            )]),
        )
        .await
        .unwrap();

    let read = stored(&records, PERSON).await.remove(0).into_text().unwrap();

    assert_eq!(read.bio.unwrap().source, PersonSource::Discogs);
    let sites: Vec<_> = read.links.into_iter().map(|link| link.site).collect();
    assert_eq!(sites, [LinkSite::Website, LinkSite::Wikipedia]);
}

/// A merge gives the survivor the absorbed artist's bio and links in each
/// language where the survivor has none of that, and leaves what the
/// survivor has in place.
#[tokio::test]
async fn a_merge_gives_the_survivor_the_texts_it_lacks_in_each_language() {
    let (records, _temp) = person().await;
    RecordsFixture::new().artist(OTHER, "Merged Name").write(&records).await;
    let wikipedia = PersonSource::Wikipedia;
    let discogs = PersonSource::Discogs;
    // The survivor has an English bio and French links.
    records
        .edit_person(
            PERSON,
            edit(vec![
                text("en", Some(("Own English bio.", wikipedia)), &[]),
                sourced(text("fr", None, &["https://example.com/own-fr"]), wikipedia),
            ]),
        )
        .await
        .unwrap();
    // The absorbed artist has English links, a French bio and a German bio
    // with a link.
    records
        .edit_person(
            OTHER,
            edit(vec![
                sourced(
                    text(
                        "en",
                        Some(("Other English bio.", discogs)),
                        &["https://example.com/other-en"],
                    ),
                    discogs,
                ),
                text("fr", Some(("Other French bio.", discogs)), &["https://example.com/other-fr"]),
                text("de", Some(("Other German bio.", discogs)), &["https://example.com/other-de"]),
            ]),
        )
        .await
        .unwrap();

    records.merge_people(PERSON, OTHER, crate::KeptName::This).await.unwrap();

    let language = |language: &str,
                    bio: Option<(&str, &str)>,
                    links: &[&str],
                    links_source: Option<&str>| LanguageText {
        language: language.to_string(),
        bio: bio.map(|(text, source)| PersonBio {
            text: text.to_string(),
            source: PersonSource::from_key(source).unwrap(),
        }),
        links_source: links_source.map(ToString::to_string),
        links: links.iter().map(ToString::to_string).collect(),
    };
    assert_eq!(
        stored(&records, PERSON).await,
        [
            language(
                "de",
                Some(("Other German bio.", "discogs")),
                &["https://example.com/other-de"],
                None
            ),
            language(
                "en",
                Some(("Own English bio.", "wikipedia")),
                &["https://example.com/other-en"],
                Some("discogs")
            ),
            language(
                "fr",
                Some(("Other French bio.", "discogs")),
                &["https://example.com/own-fr"],
                Some("wikipedia")
            ),
        ]
    );
}

/// The source the artist's name was picked from, which a test reads.
async fn name_source(records: &Records, artist: &str) -> Option<String> {
    let rows = records
        .store
        .read_rows(NameSourceOfArtistParams { artist: artist.to_string() })
        .await
        .unwrap();
    rows.into_iter().next().expect("the artist").name_source
}

/// Links stay with the source the person picked them from until they change
/// without one; a source picked again for the same links is stored too.
#[tokio::test]
async fn links_keep_the_source_they_were_picked_from() {
    let (records, _temp) = person().await;
    let picked = |links: &[&str], source| LanguageTextEdit {
        links: Some(LinksEdit { urls: links.iter().map(ToString::to_string).collect(), source }),
        ..english_edit(None, None)
    };
    let source_of = || async { stored(&records, PERSON).await[0].links_source.clone() };

    records
        .edit_person(PERSON, edit(vec![picked(&["https://a.test"], Some(PersonSource::Discogs))]))
        .await
        .unwrap();
    assert_eq!(source_of().await.as_deref(), Some("discogs"));

    // An edit that leaves the links alone leaves their source.
    records
        .edit_person(
            PERSON,
            edit(vec![english_edit(typed_from("A bio.", PersonSource::Wikipedia), None)]),
        )
        .await
        .unwrap();
    assert_eq!(source_of().await.as_deref(), Some("discogs"));

    // The same links picked from another source take that source.
    records
        .edit_person(
            PERSON,
            edit(vec![picked(&["https://a.test"], Some(PersonSource::MusicBrainz))]),
        )
        .await
        .unwrap();
    assert_eq!(source_of().await.as_deref(), Some("musicbrainz"));

    // Links that change with no source picked have none.
    records.edit_person(PERSON, edit(vec![picked(&["https://b.test"], None)])).await.unwrap();
    assert_eq!(source_of().await, None);
}

fn typed_from(text: &str, source: PersonSource) -> Option<BioEdit> {
    Some(BioEdit { text: text.to_string(), picked: Some(source) })
}

/// A name keeps the source the person picked it from until another write
/// names the artist; picking the same name from a source stores the source.
#[tokio::test]
async fn a_name_keeps_the_source_it_was_picked_from() {
    let (records, _temp) = person().await;
    let named = |name: &str, source| PersonEdit {
        name: Some(NameEdit { name: entered(name), source }),
        ..PersonEdit::default()
    };
    assert_eq!(name_source(&records, PERSON).await, None);

    records.edit_person(PERSON, named("Picked Name", Some(PersonSource::Discogs))).await.unwrap();
    assert_eq!(name_source(&records, PERSON).await.as_deref(), Some("discogs"));

    // An edit with no name leaves it, and so does the same name with no source.
    records.edit_person(PERSON, edit(vec![])).await.unwrap();
    records.edit_person(PERSON, named("Picked Name", None)).await.unwrap();
    assert_eq!(name_source(&records, PERSON).await.as_deref(), Some("discogs"));

    // The same name from another source takes it.
    records
        .edit_person(PERSON, named("Picked Name", Some(PersonSource::MusicBrainz)))
        .await
        .unwrap();
    assert_eq!(name_source(&records, PERSON).await.as_deref(), Some("musicbrainz"));

    // A new name with no source has none.
    records.edit_person(PERSON, named("Other Name", None)).await.unwrap();
    assert_eq!(name_source(&records, PERSON).await, None);
}

/// A merge gives the survivor the name it keeps with that name's source: the
/// survivor's own, or the other artist's.
#[tokio::test]
async fn a_merge_keeps_the_source_of_the_name_it_keeps() {
    for (kept, expected) in [
        (crate::KeptName::This, ("Survivor Name", "discogs")),
        (crate::KeptName::Other, ("Other Name", "musicbrainz")),
    ] {
        let (records, _temp) = person().await;
        RecordsFixture::new().artist(OTHER, "Merged Name").write(&records).await;
        let named = |name: &str, source| PersonEdit {
            name: Some(NameEdit { name: entered(name), source: Some(source) }),
            ..PersonEdit::default()
        };
        records.edit_person(PERSON, named("Survivor Name", PersonSource::Discogs)).await.unwrap();
        records.edit_person(OTHER, named("Other Name", PersonSource::MusicBrainz)).await.unwrap();

        records.merge_people(PERSON, OTHER, kept).await.unwrap();

        assert_eq!(name_source(&records, PERSON).await.as_deref(), Some(expected.1));
        let shown = records.find_person_by_id(PERSON).await.unwrap().unwrap().name;
        assert_eq!(shown, expected.0);
    }
}
