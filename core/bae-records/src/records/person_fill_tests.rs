//! A person's fill: each language's bio and links where the person keeps
//! none, with the bio's source.

use super::*;
use crate::records::person_edit::{
    BioEdit, LanguageText, LanguageTextEdit, LinksEdit, PersonBio, PersonEdit, PersonSource,
};
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::person_fill::{BioSource, FilledBio};

const PERSON: &str = "1a000000-0000-4000-8000-000000000001";

async fn person() -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new().artist(PERSON, "Some Name").write(&records).await;
    (records, temp)
}

async fn texts(records: &Records) -> Vec<LanguageText> {
    crate::test_fixtures::person_fills::texts_of(&records.store, PERSON).await
}

fn filled(language: &str, bio: Option<(&str, BioSource)>, links: &[&str]) -> FilledText {
    FilledText {
        language: language.to_string(),
        bio: bio.map(|(text, source)| FilledBio { text: text.to_string(), source }),
        links: links.iter().map(ToString::to_string).collect(),
    }
}

fn stored(language: &str, bio: Option<(&str, &str)>, links: &[&str]) -> LanguageText {
    LanguageText {
        language: language.to_string(),
        bio: bio.map(|(text, source)| PersonBio {
            text: text.to_string(),
            source: PersonSource::from_key(source).unwrap(),
        }),
        links_source: None,
        links: links.iter().map(ToString::to_string).collect(),
    }
}

/// A person who keeps nothing takes each language's bio with its source and
/// its links, which no source was picked for.
#[tokio::test]
async fn a_person_with_no_text_takes_the_fills_bio_and_links() {
    let (records, _temp) = person().await;
    let fill = PersonFill {
        texts: vec![
            filled("de", Some(("Wikipedia sagt es.", BioSource::Wikipedia)), &[]),
            filled(
                "en",
                Some(("Discogs says so.", BioSource::Discogs)),
                &["https://example.test/home", "https://example.test/fans"],
            ),
        ],
        ..PersonFill::default()
    };

    records.fill_person_for_test(PERSON, fill).await;

    assert_eq!(
        texts(&records).await,
        [
            stored("de", Some(("Wikipedia sagt es.", "wikipedia")), &[]),
            stored(
                "en",
                Some(("Discogs says so.", "discogs")),
                &["https://example.test/home", "https://example.test/fans"]
            ),
        ]
    );
}

/// A person keeps the bio and the links they have in a language, and takes
/// the fill's for each field they keep nothing of.
#[tokio::test]
async fn a_person_keeps_their_own_bio_and_links() {
    let (records, _temp) = person().await;
    let edit = |language: &str, bio: Option<&str>, links: &[&str]| LanguageTextEdit {
        language: language.to_string(),
        bio: bio.map(|text| BioEdit {
            text: text.to_string(),
            picked: Some(PersonSource::MusicBrainz),
        }),
        links: Some(LinksEdit {
            urls: links.iter().map(ToString::to_string).collect(),
            source: None,
        }),
    };
    records
        .edit_person(
            PERSON,
            PersonEdit {
                texts: vec![
                    edit("en", Some("Their own bio."), &[]),
                    edit("fr", None, &["https://example.test/own"]),
                ],
                ..PersonEdit::default()
            },
        )
        .await
        .unwrap();
    let fill = PersonFill {
        texts: vec![
            filled(
                "en",
                Some(("Discogs says so.", BioSource::Discogs)),
                &["https://example.test/a"],
            ),
            filled(
                "fr",
                Some(("Wikipédia le dit.", BioSource::Wikipedia)),
                &["https://example.test/b"],
            ),
        ],
        ..PersonFill::default()
    };

    records.fill_person_for_test(PERSON, fill).await;

    assert_eq!(
        texts(&records).await,
        [
            stored("en", Some(("Their own bio.", "musicbrainz")), &["https://example.test/a"]),
            stored("fr", Some(("Wikipédia le dit.", "wikipedia")), &["https://example.test/own"]),
        ]
    );
}

fn says(disambiguation: &str) -> bae_catalogs::musicbrainz::MbArtistSays {
    bae_catalogs::musicbrainz::MbArtistSays {
        disambiguation: Some(disambiguation.to_string()),
        kind: Some(bae_catalogs::musicbrainz::MbArtistKind::Group),
        country: Some("XX".to_string()),
        begin: Some("1990".to_string()),
        end: None,
    }
}

/// A person a fill gives what MusicBrainz says keeps it, and a later fill
/// changes nothing of it.
#[tokio::test]
async fn a_person_keeps_what_musicbrainz_said_first() {
    let (records, _temp) = person().await;
    use crate::test_fixtures::person_fills::description_of;
    assert_eq!(description_of(&records.store, PERSON).await, None);

    records
        .fill_person_for_test(
            PERSON,
            PersonFill { says: Some(says("the first")), ..PersonFill::default() },
        )
        .await;
    records
        .fill_person_for_test(
            PERSON,
            PersonFill { says: Some(says("the second")), ..PersonFill::default() },
        )
        .await;

    assert_eq!(description_of(&records.store, PERSON).await, Some(says("the first")));
}

async fn other_names(records: &Records, person: &str) -> Vec<String> {
    let statement =
        crate::records::person_names::OtherNamesOfPersonParams { artist: person.to_string() };
    let (names, _count) = records
        .store
        .read(move |sql| Ok(bae_store::statement_row(&sql, &statement)?.listed.into_names()))
        .await
        .unwrap();
    names.into_iter().map(|name| name.credit.name).collect()
}

fn names_fill(names: &[&str]) -> PersonFill {
    PersonFill {
        other_names: names.iter().map(ToString::to_string).collect(),
        ..PersonFill::default()
    }
}

/// A fill's names join the person's other names, and of two that fold to one
/// key the first stays.
#[tokio::test]
async fn a_fills_names_join_the_persons_other_names() {
    let (records, _temp) = person().await;

    records
        .fill_person_for_test(PERSON, names_fill(&["Alias One", "Alias Two", "ALIAS TWO"]))
        .await;

    assert_eq!(other_names(&records, PERSON).await, ["Alias One", "Alias Two"]);
}

/// A name that folds to the person's own name adds nothing.
#[tokio::test]
async fn a_name_that_folds_to_the_persons_own_adds_nothing() {
    let (records, _temp) = person().await;

    records.fill_person_for_test(PERSON, names_fill(&["SOME NAME"])).await;

    assert!(other_names(&records, PERSON).await.is_empty());
}

/// A name that folds to one a credit gave the person adds nothing and keeps
/// the credit's spelling.
#[tokio::test]
async fn a_name_a_credit_already_gave_the_person_keeps_its_spelling() {
    let (records, _temp) = person().await;
    records
        .edit_person(
            PERSON,
            PersonEdit {
                added_names: vec![bae_store::EnteredName::parse("Printed Name").unwrap()],
                ..Default::default()
            },
        )
        .await
        .unwrap();

    records.fill_person_for_test(PERSON, names_fill(&["PRINTED NAME"])).await;

    assert_eq!(other_names(&records, PERSON).await, ["Printed Name"]);
}
