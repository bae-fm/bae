//! The text a person's editor shows: one library language at a time.

use crate::person_editor::PersonEditTextRequest;
use crate::person_page_tests::{seeded, OTHER, PERSON};
use crate::*;
use bae_records::test_fixtures::test_records;

async fn text_for(
    db: &Store,
    artist: &str,
    language: Option<&str>,
) -> Option<bae_records::PersonText> {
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
        links: Some(vec![format!("https://example.test/{language}")]),
    }
}

async fn set_languages(db: &Store, tags: &[&str]) {
    bae_people::People::new(db.clone(), coven::FileBudget::for_test())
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

    let swedish = text_for(&db, PERSON, Some("sv")).await.unwrap();
    assert_eq!(swedish.language, "sv");
    assert_eq!(swedish.bio.unwrap().text, "Svenska ord.");
    assert_eq!(swedish.links[0].url, "https://example.test/sv");

    for asked in [None, Some("fr")] {
        let first = text_for(&db, PERSON, asked).await.unwrap();
        assert_eq!(
            (first.language.as_str(), first.bio.unwrap().text.as_str()),
            ("en", "English words.")
        );
    }

    let german = text_for(&db, PERSON, Some("de")).await.unwrap();
    assert_eq!(german.language, "de");
    assert!(german.bio.is_none() && german.links.is_empty());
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

    assert_eq!(text_for(&db, OTHER, None).await.unwrap().bio.unwrap().text, "Words.");
    assert!(text_for(&db, "0a1b2c3d-0001-4000-8000-0000000000ff", None).await.is_none());
}
