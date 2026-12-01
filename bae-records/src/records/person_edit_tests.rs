//! A person's edit: the name, the other names and each language's bio and
//! links, in one write.

use super::*;
use crate::test_fixtures::library::RecordsFixture;

const PERSON: &str = "1a000000-0000-4000-8000-000000000001";
const ABSENT: &str = "9f000000-0000-4000-8000-000000000009";

fn entered(name: &str) -> bae_store::EnteredName {
    bae_store::EnteredName::parse(name).unwrap()
}

async fn person() -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new().artist(PERSON, "Some Name").write(&records).await;
    (records, temp)
}

fn text(language: &str, bio: Option<(&str, PersonSource)>, links: &[&str]) -> LanguageTextEdit {
    LanguageTextEdit {
        language: language.to_string(),
        bio: bio.map(|(text, source)| PersonBio { text: text.to_string(), source }),
        links: links.iter().map(ToString::to_string).collect(),
    }
}

fn edit(texts: Vec<LanguageTextEdit>) -> PersonEdit {
    PersonEdit { name: entered("Some Name"), other_names: Vec::new(), texts }
}

async fn stored(records: &Records, artist: &str) -> Vec<LanguageText> {
    let rows =
        records.store.read_rows(TextsOfArtistParams { artist: artist.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.text.into_language()).collect()
}

fn english(links: &[&str]) -> LanguageText {
    LanguageText {
        language: "en".to_string(),
        bio: Some("A bio.".to_string()),
        bio_source: Some("wikipedia".to_string()),
        links: links.iter().map(ToString::to_string).collect(),
    }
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
    assert_eq!(kept[0], english(&["https://en.wikipedia.org/wiki/X", "https://example.com/a"]));
    assert_eq!(kept[1].language, "ru");
    assert_eq!(kept[1].bio_source.as_deref(), Some("musicbrainz"));
    assert_eq!(kept.len(), 2);
}

/// A language the edit names replaces what the person had in it; a language
/// it leaves out stays as it was; a language with no bio and no links keeps
/// nothing.
#[tokio::test]
async fn an_edit_replaces_the_languages_it_names_and_clears_an_empty_one() {
    let (records, _temp) = person().await;
    records
        .edit_person(
            PERSON,
            edit(vec![
                text("en", Some(("A bio.", PersonSource::Wikipedia)), &["https://example.com/a"]),
                text("de", Some(("Bio.", PersonSource::Discogs)), &[]),
            ]),
        )
        .await
        .unwrap();

    records
        .edit_person(
            PERSON,
            edit(vec![
                text("en", Some(("A bio.", PersonSource::Wikipedia)), &["https://example.com/b"]),
                text("de", None, &[]),
            ]),
        )
        .await
        .unwrap();

    assert_eq!(stored(&records, PERSON).await, [english(&["https://example.com/b"])]);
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
    assert_eq!((kept[0].bio.as_deref(), kept[0].links.len()), (None, 1));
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
        |name: &str, texts| PersonEdit { name: entered(name), other_names: Vec::new(), texts };

    let bad_link = named("Renamed", vec![text("en", None, &["not a link"])]);
    assert!(matches!(
        records.edit_person(PERSON, bad_link).await,
        Err(WriteError::Refused(ArtistEditRefusal::InvalidLink(_)))
    ));
    let bad_tag = named("Renamed", vec![text("not a tag", None, &[])]);
    assert!(matches!(
        records.edit_person(PERSON, bad_tag).await,
        Err(WriteError::Refused(ArtistEditRefusal::InvalidLanguage(_)))
    ));
    let twice = named("Renamed", vec![text("en", None, &[]), text("EN", None, &[])]);
    assert!(matches!(
        records.edit_person(PERSON, twice).await,
        Err(WriteError::Refused(ArtistEditRefusal::InvalidLanguage(_)))
    ));
    assert!(matches!(
        records.edit_person(ABSENT, named("Renamed", vec![])).await,
        Err(WriteError::Refused(ArtistEditRefusal::ArtistMissing(_)))
    ));
    assert_eq!(records.find_artist_by_id(PERSON).await.unwrap().unwrap().name, "Some Name");
}

/// The name and the other names change with the texts: a name is renamed or
/// removed with every credit linking it.
#[tokio::test]
async fn the_name_and_other_names_change_in_the_same_write() {
    let (records, _temp) = person().await;
    records.add_artist_credit_name(PERSON, &entered("Alias One")).await.unwrap();
    records.add_artist_credit_name(PERSON, &entered("Alias Two")).await.unwrap();
    let one = crate::credits::CreditName::of("Alias One").key;
    let two = crate::credits::CreditName::of("Alias Two").key;

    records
        .edit_person(
            PERSON,
            PersonEdit {
                name: entered("New Name"),
                other_names: vec![
                    OtherNameEdit::Rename { key: one, name: entered("Alias Uno") },
                    OtherNameEdit::Remove { key: two },
                ],
                texts: vec![text("en", Some(("A bio.", PersonSource::Wikipedia)), &[])],
            },
        )
        .await
        .unwrap();

    assert_eq!(records.find_artist_by_id(PERSON).await.unwrap().unwrap().name, "New Name");
    let names = records
        .store
        .read_rows(crate::records::artist_credit_names::OtherNamesOfArtistParams {
            artist: PERSON.to_string(),
        })
        .await
        .unwrap();
    let names: Vec<_> = names
        .into_iter()
        .flat_map(|row| row.listed.into_names().0)
        .map(|name| name.credit.name)
        .collect();
    assert_eq!(names, ["Alias Uno"]);
    assert_eq!(stored(&records, PERSON).await.len(), 1);
}

/// One person's texts are none of another's.
#[tokio::test]
async fn the_texts_of_two_people_stay_apart() {
    let (records, _temp) = person().await;
    RecordsFixture::new()
        .artist("2b000000-0000-4000-8000-000000000002", "Other")
        .write(&records)
        .await;
    records
        .edit_person(PERSON, edit(vec![text("en", Some(("A bio.", PersonSource::Wikipedia)), &[])]))
        .await
        .unwrap();
    assert!(stored(&records, "2b000000-0000-4000-8000-000000000002").await.is_empty());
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
    assert_eq!(sites, [LinkSite::Other("example.com".to_string()), LinkSite::Wikipedia]);
}
