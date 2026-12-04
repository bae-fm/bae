//! The text a person's editor shows: one library language at a time.

use crate::person_editor::{PersonEditText, PersonEditTextRequest};
use crate::person_page_tests::{seeded, OTHER, PERSON};
use crate::*;
use bae_records::test_fixtures::test_records;

async fn text_for(db: &Store, artist: &str, language: Option<&str>) -> Option<PersonEditText> {
    let request = PersonEditTextRequest {
        artist_id: artist.to_string(),
        language: language.map(str::to_string),
    };
    LibraryViews::new(db.clone())
        .subscribe_person_edit_text(Some(request))
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap()
}

fn picked(language: &str, text: &str) -> bae_records::LanguageTextEdit {
    bae_records::LanguageTextEdit {
        language: language.to_string(),
        bio: Some(bae_records::BioEdit {
            text: text.to_string(),
            picked: Some(bae_records::PersonSource::Wikipedia),
        }),
        links: Some(bae_records::LinksEdit {
            urls: vec![format!("https://example.test/{language}")],
            source: None,
        }),
    }
}

async fn set_languages(db: &Store, tags: &[&str]) {
    bae_members::Profiles::new(db.clone(), coven::FileBudget::for_test())
        .set_library_languages(tags.iter().map(|tag| tag.to_string()).collect())
        .await
        .unwrap();
}

/// The editor shows the language it asks for, and the library's first when it
/// asks for none or for one the library doesn't keep; a language the person
/// keeps nothing in shows no bio and no links.
#[tokio::test]
async fn the_editor_shows_the_asked_library_language() {
    let (db, _tmp) = seeded().await;
    set_languages(&db, &["en", "sv", "de"]).await;
    let edit = bae_records::PersonEdit {
        texts: vec![picked("en", "English words."), picked("sv", "Svenska ord.")],
        ..Default::default()
    };
    test_records(&db).edit_person(PERSON, edit).await.unwrap();

    let swedish = text_for(&db, PERSON, Some("sv")).await.unwrap().text;
    assert_eq!(swedish.language, "sv");
    assert_eq!(swedish.bio.unwrap().text, "Svenska ord.");
    assert_eq!(swedish.links[0].url, "https://example.test/sv");

    for asked in [None, Some("fr")] {
        let first = text_for(&db, PERSON, asked).await.unwrap().text;
        assert_eq!(
            (first.language.as_str(), first.bio.unwrap().text.as_str()),
            ("en", "English words.")
        );
    }

    let german = text_for(&db, PERSON, Some("de")).await.unwrap();
    assert_eq!(german.text.language, "de");
    assert!(german.text.bio.is_none() && german.text.links.is_empty());
    // The languages mark the one the fields show, in the library's order.
    let marked = |text: &PersonEditText| {
        text.languages
            .as_ref()
            .unwrap()
            .iter()
            .map(|language| (language.language.tag.clone(), language.selected))
            .collect::<Vec<_>>()
    };
    let expected =
        |selected: &str| ["en", "sv", "de"].map(|tag| (tag.to_string(), tag == selected)).to_vec();
    assert_eq!(marked(&german), expected("de"));
    assert_eq!(marked(&text_for(&db, PERSON, None).await.unwrap()), expected("en"));
    assert_eq!(marked(&text_for(&db, PERSON, Some("fr")).await.unwrap()), expected("en"));
}

/// A library with one language offers no language to pick.
#[tokio::test]
async fn a_library_with_one_language_offers_no_language_control() {
    let (db, _tmp) = seeded().await;
    set_languages(&db, &["en"]).await;
    assert!(text_for(&db, PERSON, None).await.unwrap().languages.is_none());
}

/// An artist merged away shows the text of the artist it shows as, and an
/// artist the library lacks shows nothing.
#[tokio::test]
async fn the_editor_follows_merges_and_misses_nobody() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    let edit =
        bae_records::PersonEdit { texts: vec![picked("en", "Words.")], ..Default::default() };
    records.edit_person(PERSON, edit).await.unwrap();
    records.merge_artists(PERSON, OTHER, bae_records::KeptName::This).await.unwrap();

    assert_eq!(text_for(&db, OTHER, None).await.unwrap().text.bio.unwrap().text, "Words.");
    assert!(text_for(&db, "0a1b2c3d-0001-4000-8000-0000000000ff", None).await.is_none());
}

/// The editor names the source the person picked the name and the language's
/// links from, and follows the person as they pick others.
#[tokio::test]
async fn the_editor_names_the_sources_of_the_name_and_links() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    let first = text_for(&db, PERSON, None).await.unwrap();
    assert_eq!((first.name_source, first.text.links_source), (None, None));

    let edit = bae_records::PersonEdit {
        name: Some(bae_records::NameEdit {
            name: bae_store::EnteredName::parse("Picked Name").unwrap(),
            source: Some(bae_records::PersonSource::Discogs),
        }),
        texts: vec![{
            let mut edit = picked("en", "Words.");
            edit.links.as_mut().unwrap().source = Some(bae_records::PersonSource::MusicBrainz);
            edit
        }],
        ..Default::default()
    };
    records.edit_person(PERSON, edit).await.unwrap();

    let shown = text_for(&db, PERSON, None).await.unwrap();
    assert_eq!(shown.name_source, Some(bae_records::PersonSource::Discogs));
    assert_eq!(shown.text.links_source, Some(bae_records::PersonSource::MusicBrainz));
}
